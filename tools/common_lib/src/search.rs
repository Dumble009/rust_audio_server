use crate::{
    file::{append_line, create_if_not_exist},
    hash::calc_hash,
};

use std::{collections::HashSet, fs};

pub struct Search {
    root_dir: String,
}

impl Search {
    pub fn new(root_dir: &str) -> Self {
        Search {
            root_dir: String::from(root_dir),
        }
    }
    pub fn index(&self, key: &str, val: &str) -> Result<(), String> {
        if let Err(e) = create_if_not_exist(&self.root_dir) {
            return Err(format!("{}", e));
        }

        let key_len = key.chars().count();
        let mut used_keys: HashSet<u64> = HashSet::new();

        for i in 0..key_len {
            for j in i..key_len {
                // &str のインデックスはバイト単位でのアクセスになるので、
                // i 番目の文字と j 番目の文字の先頭バイトで部分文字列を作る。
                // 末尾の文字まで含むときには j+1 番目の文字が存在しないので end を key 全体の末尾にする。
                let start = key.char_indices().nth(i).unwrap().0;
                let end = if j < key_len - 1 {
                    key.char_indices().nth(j + 1).unwrap().0
                } else {
                    key.len()
                };
                let part = &key[start..end];
                println!("make index for {}", part);
                let hash = calc_hash(part);

                if used_keys.contains(&hash) {
                    continue;
                }

                used_keys.insert(hash);

                let path = format!("{}/{}", self.root_dir, hash);

                if let Err(e) = append_line(&path, val) {
                    return Err(format!("{}", e));
                }
            }
        }

        Ok(())
    }

    pub fn search(&self, query: &str) -> Vec<String> {
        let mut v = Vec::new();
        let queries: Vec<&str> = query.split(' ').collect();

        for q in queries {
            let temp_v = self.search_impl(q);
            for value in temp_v {
                if v.contains(&value) {
                    continue;
                }
                v.push(value);
            }
        }

        v
    }

    fn search_impl(&self, query: &str) -> Vec<String> {
        let mut v = Vec::new();

        let hash = calc_hash(query);
        println!("search for hash {}", hash);
        let path = format!("{}/{}", self.root_dir, hash);
        if !fs::exists(&path).unwrap() {
            return v;
        }

        let file_content = fs::read_to_string(&path).unwrap();
        let values: Vec<&str> = file_content.split('\n').collect();

        for value in values {
            if value.is_empty() {
                continue;
            }
            v.push(String::from(value));
        }

        v
    }
}

#[cfg(test)]
pub mod test {
    use super::*;
    use crate::file;
    use std::fs;

    #[test]
    fn search_test1() {
        // 複数の要素を上手く検索できるか
        const TEST_DIR: &str = "./search_test1";
        file::reset_dir(TEST_DIR).unwrap();

        let search = Search::new(TEST_DIR);

        let key1 = "012";
        let val1 = "val1";
        let key2 = "013";
        let val2 = "val2";
        search.index(key1, val1).unwrap();

        search.index(key2, val2).unwrap();

        let hash_0 = calc_hash("0");
        let hash_1 = calc_hash("1");
        let hash_2 = calc_hash("2");
        let hash_3 = calc_hash("3");
        let hash_01 = calc_hash("01");
        let hash_12 = calc_hash("12");
        let hash_13 = calc_hash("13");
        let hash_012 = calc_hash("012");
        let hash_013 = calc_hash("013");

        let hashes = vec![
            hash_0, hash_1, hash_2, hash_3, hash_01, hash_12, hash_13, hash_012, hash_013,
        ];

        // 不要なディレクトリは作られていないか?
        let dir = fs::read_dir(TEST_DIR).unwrap();
        assert_eq!(9, dir.count());

        for hash in hashes {
            assert!(fs::exists(format!("{}/{}", TEST_DIR, hash)).unwrap());
            let file_path = format!("{}/{}", TEST_DIR, hash);
            assert!(fs::exists(&file_path).unwrap());

            let expected_content = if hash == hash_0 || hash == hash_1 || hash == hash_01 {
                "val1\nval2\n"
            } else if hash == hash_2 || hash == hash_12 || hash == hash_012 {
                "val1\n"
            } else if hash == hash_3 || hash == hash_13 || hash == hash_013 {
                "val2\n"
            } else {
                panic!("This doesn't happen");
            };

            let actual_content = fs::read_to_string(&file_path).unwrap();
            assert_eq!(expected_content, actual_content);
        }

        let result = search.search("1");
        assert_eq!(result.len(), 2);
        assert!(result.contains(&String::from("val1")));
        assert!(result.contains(&String::from("val2")));

        let result = search.search("3");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val2")));

        let result = search.search("3 1");
        assert_eq!(result.len(), 2);
        assert!(result.contains(&String::from("val1")));
        assert!(result.contains(&String::from("val2")));

        fs::remove_dir_all(TEST_DIR).unwrap();
    }

    #[test]
    fn search_test2() {
        // 同じ部分文字列を含む要素を上手く検索できるか
        const TEST_DIR: &str = "./search_test2";
        file::reset_dir(TEST_DIR).unwrap();

        let search = Search::new(TEST_DIR);

        let key1 = "000";
        let val1 = "val1";
        search.index(key1, val1).unwrap();

        let hash_0 = calc_hash("0");
        let hash_00 = calc_hash("00");
        let hash_000 = calc_hash("000");

        let hashes = vec![hash_0, hash_00, hash_000];

        // 不要なディレクトリは作られていないか?
        let dir = fs::read_dir(TEST_DIR).unwrap();
        assert_eq!(3, dir.count());

        for hash in hashes {
            assert!(fs::exists(format!("{}/{}", TEST_DIR, hash)).unwrap());
            let file_path = format!("{}/{}", TEST_DIR, hash);
            assert!(fs::exists(&file_path).unwrap());

            let expected_content = "val1\n";

            let actual_content = fs::read_to_string(&file_path).unwrap();
            assert_eq!(expected_content, actual_content);
        }

        let result = search.search("0");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = search.search("00");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = search.search("0 00");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        fs::remove_dir_all(TEST_DIR).unwrap();
    }

    #[test]
    fn search_test3() {
        // マルチバイト文字を含むキーを上手く扱えるか
        const TEST_DIR: &str = "./search_test3";
        file::reset_dir(TEST_DIR).unwrap();

        let search = Search::new(TEST_DIR);

        let key1 = "日本語";
        let val1 = "val1";
        search.index(key1, val1).unwrap();

        let hash_1 = calc_hash("日");
        let hash_2 = calc_hash("本");
        let hash_3 = calc_hash("語");
        let hash_4 = calc_hash("日本");
        let hash_5 = calc_hash("本語");
        let hash_6 = calc_hash("日本語");

        let hashes = vec![hash_1, hash_2, hash_3, hash_4, hash_5, hash_6];

        // 不要なディレクトリは作られていないか?
        let dir = fs::read_dir(TEST_DIR).unwrap();
        assert_eq!(6, dir.count());

        for hash in hashes {
            assert!(fs::exists(format!("{}/{}", TEST_DIR, hash)).unwrap());
            let file_path = format!("{}/{}", TEST_DIR, hash);
            assert!(fs::exists(&file_path).unwrap());

            let expected_content = "val1\n";

            let actual_content = fs::read_to_string(&file_path).unwrap();
            assert_eq!(expected_content, actual_content);
        }

        let result = search.search("日");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = search.search("日本");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = search.search("日本語");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        fs::remove_dir_all(TEST_DIR).unwrap();
    }
}
