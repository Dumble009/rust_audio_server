use std::collections::HashMap;

pub struct JsonObject {
    pub tree: HashMap<String, JsonVal>,
}

impl JsonObject {
    pub fn new() -> Self {
        JsonObject {
            tree: HashMap::new(),
        }
    }
}

impl Default for JsonObject {
    fn default() -> Self {
        Self::new()
    }
}

pub enum JsonVal {
    Integer(i64),
    String(String),
    Array(Vec<JsonVal>),
    Object(Box<JsonObject>),
}

fn is_ignorable_character(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n'
}

const DEBUG_JSON: bool = false;
fn print_parse_process(json: &str, index: usize, process_name: &str) {
    if !DEBUG_JSON {
        return;
    }

    println!("----------");
    println!("{} json:\n {}", process_name, &json[0..index]);
    println!("----------\n");
}

// parse_xxx 系関数の index にはパース対象の先頭のインデックスが入っている (スペースなどが先頭に含まれている可能性あり)
// つまり、 parse_xxx 関数を抜けるときには、自分が最後に見たところから1つインデックスを進めておく必要がある

fn parse_trailing_spaces_and_comma(json: &str, index: usize) -> usize {
    print_parse_process(json, index, "parse_trailing_spaces_and_comma");
    for (i, c) in json[index..].chars().enumerate() {
        if is_ignorable_character(c) {
            continue;
        }

        if c == ',' {
            return index + i + 1;
        }

        return index + i;
    }

    panic!("Json Parse Error! failed to parse trailing spaces and a comma. json ends suddenly.\n");
}

fn parse_string(json: &str, index: usize) -> (String, usize) {
    print_parse_process(json, index, "process_string");
    let mut value = String::new();

    let mut is_parsing_value = false;
    let mut is_after_escape = false;

    // 文字列にはマルチバイト文字が含まれている可能性があるので、文字数=&strのインデックスではないことに注意
    let mut i = 0;
    for c in json[index..].chars() {
        i += c.len_utf8();
        if !is_parsing_value {
            if is_ignorable_character(c) {
                continue;
            }

            if c == '\"' {
                is_parsing_value = true;
                continue;
            }

            panic!(
                "Json Parse Error! invalid character {} [{:?}] exists before a string literal.\n",
                c, c
            );
        }

        if c == '\"' {
            if is_after_escape {
                value.push('\"');
                is_after_escape = false;
                continue;
            } else {
                return (value, index + i);
            }
        }

        if c == '\\' {
            if is_after_escape {
                value.push('\\');
                is_after_escape = false;
                continue;
            } else {
                is_after_escape = true;
                continue;
            }
        }

        value.push(c);
    }

    if !is_parsing_value {
        panic!(
            "Json Parse Error! failed to parse string literal. There is no starting double quotation.\n"
        );
    } else {
        panic!(
            "Json Parse Error! failed to parse string literal. There is no ending double quotation.\n"
        );
    }
}

// このライブラリでは整数値しか扱わない
fn parse_integer(json: &str, index: usize) -> (i64, usize) {
    print_parse_process(json, index, "parse_integer");
    let mut value: i64 = 0;
    let mut is_parsing_value = false;
    let mut is_minus = false;
    for (i, c) in json[index..].chars().enumerate() {
        if !is_parsing_value {
            if is_ignorable_character(c) {
                continue;
            }

            if c.is_numeric() {
                value += c.to_digit(10).unwrap() as i64;
                is_parsing_value = true;
            }

            if c == '-' {
                is_minus = true;
                is_parsing_value = true;
            }
        } else {
            if c.is_numeric() {
                value *= 10;
                value += c.to_digit(10).unwrap() as i64;
            } else {
                // 小数点は扱わない
                if !is_minus {
                    return (value, index + i);
                } else {
                    return (-value, index + i);
                }
            }
        }
    }

    panic!("Json Parse Error! failed to parse number.\n")
}

fn parse_colon(json: &str, index: usize) -> usize {
    print_parse_process(json, index, "parse_colon");
    for (i, c) in json[index..].chars().enumerate() {
        if is_ignorable_character(c) {
            continue;
        }

        if c == ':' {
            return index + i + 1;
        }

        panic!(
            "Json Parse Error! failed to parse colon. There is an invalid character before a colon.\n"
        );
    }

    panic!("Json Parse Error!: no colon \n");
}

fn parse_literal(json: &str, index: usize) -> (JsonVal, usize) {
    print_parse_process(json, index, "parse_literal");
    for (i, c) in json[index..].chars().enumerate() {
        if is_ignorable_character(c) {
            continue;
        }

        if c == '\"' {
            let (val, head) = parse_string(json, index + i);
            return (JsonVal::String(val), head);
        }

        if c.is_numeric() {
            // TODO: 数値のパース関数を実装してここで呼ぶ
            let (val, head) = parse_integer(json, index + i);
            return (JsonVal::Integer(val), head);
        }

        if c == '{' {
            return parse_object(json, index + i);
        }

        if c == '[' {
            return parse_array(json, index + i);
        }
    }

    panic!("Json Parse Error! failed to parse literal. There is no literal.\n");
}

fn parse_array(json: &str, index: usize) -> (JsonVal, usize) {
    print_parse_process(json, index, "parse_array");
    let mut array = Vec::new();

    let mut i = index;
    for (j, c) in json[index..].chars().enumerate() {
        if is_ignorable_character(c) {
            continue;
        }

        if c == '[' {
            i += j;
            break;
        }

        panic!(
            "Json Parse Error! failed to parse array. There is no starting bracket. \n last character={}",
            c
        );
    }
    i += 1;

    loop {
        if json[i..].starts_with(']') {
            i += 1;
            return (JsonVal::Array(array), i);
        }

        if i >= json.len() - 1 {
            panic!("Json Parse Error! failed to parse array. There is no ending bracket. \n");
        }

        // <literal>
        let (value, head) = parse_literal(json, i);
        array.push(value);

        let head = parse_trailing_spaces_and_comma(json, head);
        i = head;
    }
}

fn parse_object(json: &str, index: usize) -> (JsonVal, usize) {
    print_parse_process(json, index, "parse_object");
    let mut obj = Box::new(JsonObject::new());

    let mut i = index;
    for (j, c) in json[index..].chars().enumerate() {
        if is_ignorable_character(c) {
            continue;
        }

        if c == '{' {
            i += j;
            break;
        }

        panic!("Json Parse Error! failed to parse object. There is no starting brace.\n");
    }
    i += 1;

    loop {
        if json[i..].starts_with('}') {
            i += 1;
            return (JsonVal::Object(obj), i);
        }

        if i >= json.len() - 1 {
            panic!("Json Parse Error! failed to parse object. There is no ending brace.\n");
        }

        // "name" : <literal>
        let (name, head) = parse_string(json, i);
        let head = parse_colon(json, head);
        let (value, head) = parse_literal(json, head);
        obj.tree.insert(name, value);

        let head = parse_trailing_spaces_and_comma(json, head);

        i = head;
    }
}

pub fn parse(json: &str) -> Box<JsonObject> {
    // json 文書全体は一つの Object になっているはず
    let (obj, _) = parse_object(json, 0);

    if let JsonVal::Object(obj) = obj {
        return obj;
    }

    panic!(
        "Json Parse Error! failed to parse document. parse_object returned invalid type of JsonVal. \n"
    );
}

// json 文字列を生成するときに使用する関数。
// 文字列リテラルのダブルクオテーションをエスケープ処理する
pub fn escape_string(s: &str) -> String {
    let mut ret_str = String::new();
    for c in s.chars() {
        if c == '\"' {
            ret_str.push('\\');
        }
        ret_str.push(c);
    }

    ret_str
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_num(actual: &JsonVal, expect: i64) {
        if let JsonVal::Integer(num) = actual {
            assert_eq!(*num, expect);
        } else {
            assert!(false);
        }
    }

    fn assert_str(actual: &JsonVal, expect: &str) {
        if let JsonVal::String(str) = actual {
            assert_eq!(str.as_str(), expect);
        } else {
            assert!(false);
        }
    }

    #[test]
    fn json_parse_test() {
        let json = r#"
        {
            "num": 1,
            "str": "This is String. escape \" \\",
            "array" : [
            0,
            1,
            2
            ],
            "obj" : {
                "obj_num": 210,
                "obj_str": "string in object",
                "obj_array": [
                    {
                        "str1": "str1",
                        "str2": "str2",
                        "str3": "str3"
                    }
                    {
                        "str1": "str4",
                        "str2": "str5",
                        "str3": "str6"
                    }
                ]
            } 
        }
        "#;

        let json_object = parse(json).tree;
        assert_num(&json_object["num"], 1);
        assert_str(&json_object["str"], "This is String. escape \" \\");

        let val = &json_object["array"];
        if let JsonVal::Array(array) = val {
            for (i, elem) in array.iter().enumerate() {
                if let JsonVal::Integer(val) = elem {
                    assert_eq!(i, *val as usize);
                } else {
                    assert!(false);
                }
            }
        } else {
            assert!(false);
        }

        let val = &json_object["obj"];
        if let JsonVal::Object(obj) = val {
            let json_object = &obj.tree;
            assert_num(&json_object["obj_num"], 210);
            assert_str(&json_object["obj_str"], "string in object");

            let val = &json_object["obj_array"];
            if let JsonVal::Array(array) = val {
                for (i, elem) in array.iter().enumerate() {
                    if i == 0 {
                        if let JsonVal::Object(val) = elem {
                            assert_str(&val.tree["str1"], "str1");
                            assert_str(&val.tree["str2"], "str2");
                            assert_str(&val.tree["str3"], "str3");
                        } else {
                            assert!(false);
                        }
                    } else if i == 1 {
                        if let JsonVal::Object(val) = elem {
                            assert_str(&val.tree["str1"], "str4");
                            assert_str(&val.tree["str2"], "str5");
                            assert_str(&val.tree["str3"], "str6");
                        } else {
                            assert!(false);
                        }
                    } else {
                        assert!(false);
                    }
                }
            }
        } else {
            assert!(false);
        }
    }

    #[test]
    fn string_escape_test() {
        let orig_str = "this is \"string literal\".";
        let escaped_str = escape_string(orig_str);
        assert_eq!("this is \\\"string literal\\\".", escaped_str);
    }
}
