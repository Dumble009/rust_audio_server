use std::hash::{DefaultHasher, Hash, Hasher};
pub fn calc_hash(str: &str) -> u64 {
    let mut s = DefaultHasher::new();
    str.hash(&mut s);
    s.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_test() {
        let str1 = "hogehogehoge";
        let str2 = "hogehogehoge";
        let str3 = "fugafugafuga";

        let hash1 = calc_hash(&str1);
        let hash2 = calc_hash(&str2);
        let hash3 = calc_hash(&str3);

        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }
}
