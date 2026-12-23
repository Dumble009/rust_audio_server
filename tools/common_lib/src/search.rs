use crate::hash::calc_hash;

use std::{
    collections::{HashMap, HashSet},
    fs::{self, OpenOptions},
    io::Write,
};

pub struct Indexer {
    index_path: String,
    index_cache: String,
}

impl Indexer {
    pub fn new(index_path: &str) -> Self {
        Indexer {
            index_path: String::from(index_path),
            index_cache: String::new(),
        }
    }

    pub fn index(&mut self, key: &str, val: &str) -> Result<(), String> {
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
                let part = &key[start..end].to_lowercase();
                println!("make index for {}", part);
                let key_hash = calc_hash(part);

                if used_keys.contains(&key_hash) {
                    continue;
                }

                used_keys.insert(key_hash);

                self.index_cache += &format!("{}:{}\n", key_hash, val);
            }
        }

        Ok(())
    }

    pub fn flush(&self) {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.index_path)
            .unwrap();

        file.write_all(self.index_cache.as_bytes()).unwrap();
    }
}

pub struct Searcher {
    index_path: String,
    table: HashMap<u64, Vec<String>>,
}

impl Searcher {
    pub fn new(index_path: &str) -> Self {
        let mut search = Searcher {
            index_path: String::from(index_path),
            table: HashMap::new(),
        };

        search.make_table();

        search
    }

    fn make_table(&mut self) {
        if !fs::exists(&self.index_path).unwrap() {
            return;
        }

        let file = fs::read_to_string(&self.index_path).unwrap();

        for line in file.lines() {
            let key_val: Vec<&str> = line.split(':').collect();
            if key_val.len() != 2 {
                println!(
                    "invalid line detected in index {}. line is {}",
                    self.index_path, line
                );
                continue;
            }

            let key = key_val[0].parse().unwrap();
            let val = key_val[1].parse().unwrap();

            if !self.table.contains_key(&key) {
                self.table.insert(key, vec![val]);
            } else {
                self.table.get_mut(&key).unwrap().push(val);
            }
        }
    }

    pub fn search(&self, query: &str) -> Vec<String> {
        let mut v = Vec::new();
        let queries: Vec<u64> = query
            .split(' ')
            .map(|x| calc_hash(&x.to_lowercase()))
            .collect();

        println!("queries {:?}", queries);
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

    fn search_impl(&self, query: u64) -> Vec<String> {
        if !self.table.contains_key(&query) {
            Vec::new()
        } else {
            self.table.get(&query).unwrap().clone()
        }
    }
}

#[cfg(test)]
pub mod test {
    use super::*;
    use crate::file;

    #[test]
    fn search_test1() {
        // 複数の要素を上手く検索できるか
        const SEARCH_TEST_DIR: &str = "./test/search_test1";
        const TEST_PATH: &str = "./test/search_test1/index1.txt";
        file::reset_dir(SEARCH_TEST_DIR).unwrap();

        let mut indexer = Indexer::new(TEST_PATH);

        let key1 = "012";
        let val1 = "val1";
        let key2 = "013";
        let val2 = "val2";
        indexer.index(key1, val1).unwrap();
        indexer.index(key2, val2).unwrap();
        indexer.flush();

        let searcher = Searcher::new(TEST_PATH);

        let result = searcher.search("1");
        assert_eq!(result.len(), 2);
        assert!(result.contains(&String::from("val1")));
        assert!(result.contains(&String::from("val2")));

        let result = searcher.search("3");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val2")));

        let result = searcher.search("3 1");
        assert_eq!(result.len(), 2);
        assert!(result.contains(&String::from("val1")));
        assert!(result.contains(&String::from("val2")));
    }

    #[test]
    fn search_test2() {
        // 同じ部分文字列を含む要素を上手く検索できるか
        const SEARCH_TEST_DIR: &str = "./test/search_test2";
        const TEST_PATH: &str = "./test/search_test2/index2.txt";
        file::reset_dir(SEARCH_TEST_DIR).unwrap();

        let mut indexer = Indexer::new(TEST_PATH);

        let key1 = "000";
        let val1 = "val1";
        indexer.index(key1, val1).unwrap();
        indexer.flush();

        let searcher = Searcher::new(TEST_PATH);

        let result = searcher.search("0");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = searcher.search("00");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = searcher.search("0 00");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));
    }

    #[test]
    fn search_test3() {
        // マルチバイト文字を含むキーを上手く扱えるか
        const SEARCH_TEST_DIR: &str = "./test/search_test3";
        const TEST_PATH: &str = "./test/search_test3/index3.txt";
        file::reset_dir(SEARCH_TEST_DIR).unwrap();

        let mut indexer = Indexer::new(TEST_PATH);

        let key1 = "日本語";
        let val1 = "val1";
        indexer.index(key1, val1).unwrap();
        indexer.flush();

        let searcher = Searcher::new(TEST_PATH);

        let result = searcher.search("日");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = searcher.search("日本");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = searcher.search("日本語");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));
    }

    #[test]
    fn search_test4() {
        // マルチバイト文字を含むキーを上手く扱えるか
        const SEARCH_TEST_DIR: &str = "./test/search_test4";
        const TEST_PATH: &str = "./test/search_test4/index4.txt";
        file::reset_dir(SEARCH_TEST_DIR).unwrap();

        let mut indexer = Indexer::new(TEST_PATH);

        let key1 = "日本語English";
        let val1 = "val1";
        indexer.index(key1, val1).unwrap();
        indexer.flush();

        let searcher = Searcher::new(TEST_PATH);

        let result = searcher.search("日");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = searcher.search("日本");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        let result = searcher.search("日本語");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));

        // 大文字小文字は区別しない
        let result = searcher.search("english");
        assert_eq!(result.len(), 1);
        assert!(result.contains(&String::from("val1")));
    }
}
