pub fn decode(url: &str) -> Result<String, String> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut is_after_encoded = false;
    let mut after_encoded_character_count = 0;
    let mut escaped_byte = 0;
    for c in url.chars() {
        if is_after_encoded {
            let half_byte = match c {
                '0' => 0,
                '1' => 1,
                '2' => 2,
                '3' => 3,
                '4' => 4,
                '5' => 5,
                '6' => 6,
                '7' => 7,
                '8' => 8,
                '9' => 9,
                'a' | 'A' => 10,
                'b' | 'B' => 11,
                'c' | 'C' => 12,
                'd' | 'D' => 13,
                'e' | 'E' => 14,
                'f' | 'F' => 15,
                _ => return Err(format!("Invalid character {} is included in a url.", c)),
            };

            if after_encoded_character_count == 0 {
                escaped_byte |= half_byte << 4;
                after_encoded_character_count = 1;
            } else {
                escaped_byte |= half_byte;
                bytes.push(escaped_byte);
                is_after_encoded = false;
            }
        } else {
            let mut buffer = [0; 4];
            if c.is_alphanumeric() || c == '-' || c == '.' || c == '_' || c == '~' {
                let s = c.encode_utf8(&mut buffer);
                let valid_bytes = s.len();
                for val in buffer.iter().take(valid_bytes) {
                    bytes.push(*val);
                }
            } else if c == '+' {
                bytes.push(b' ');
            } else if c == '%' {
                is_after_encoded = true;
                after_encoded_character_count = 0;
                escaped_byte = 0;
            } else {
                return Err(format!("Invalid character {} is included in a url.", c));
            }
        }
    }

    let utf8_str = String::from_utf8(bytes);
    match utf8_str {
        Ok(val) => Ok(val),
        Err(e) => Err(format!("Failed to parse utf8. reason={}", e)),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_decode() {
        let orig_str = "これは日本語のテキストです。Japanese Text!_\"";
        let encoded_str = "%E3%81%93%E3%82%8C%E3%81%AF%E6%97%A5%E6%9C%AC%E8%AA%9E%E3%81%AE%E3%83%86%E3%82%AD%E3%82%B9%E3%83%88%E3%81%A7%E3%81%99%E3%80%82Japanese+Text%21_%22";
        let actual_str = decode(encoded_str);
        assert!(actual_str.is_ok());
        assert_eq!(orig_str, actual_str.unwrap().as_str());
    }
}
