use std::fs::OpenOptions;
use std::io::{Read, Write};

pub struct Favorite {
    music_ids: Vec<String>,
    db_path: String,
}

impl Favorite {
    pub fn new(db_path: &str) -> Self {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(db_path)
            .unwrap();

        let mut db_content = String::new();
        file.read_to_string(&mut db_content).unwrap();
        let music_ids: Vec<String> = db_content
            .split('\n')
            .map(String::from)
            .filter(|x| !x.is_empty())
            .collect();

        Favorite {
            music_ids,
            db_path: String::from(db_path),
        }
    }

    fn write_to_db(&self) {
        let mut db_content = String::new();
        for (i, music_id) in self.music_ids.iter().enumerate() {
            db_content += music_id;

            if i != self.music_ids.len() - 1 {
                db_content += "\n";
            }
        }

        let mut file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .create(true)
            .open(&self.db_path)
            .unwrap();
        file.write_all(db_content.as_bytes()).unwrap();
    }

    pub fn add(&mut self, music_id: &str) {
        if self.music_ids.contains(&String::from(music_id)) {
            return;
        }

        self.music_ids.push(String::from(music_id));
        self.write_to_db();
    }

    pub fn remove(&mut self, removed_music_id: &str) {
        if !self.music_ids.contains(&String::from(removed_music_id)) {
            return;
        }

        let mut new_music_ids = Vec::new();

        for music_id in &self.music_ids {
            if *music_id == removed_music_id {
                continue;
            }
            new_music_ids.push(music_id.clone());
        }

        self.music_ids = new_music_ids;
        self.write_to_db();
    }

    pub fn get(&self) -> &Vec<String> {
        &self.music_ids
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fs;

    #[test]
    fn favorite_test() {
        const TEST_FAVORITE_DB_PATH: &str = "./test/favorite.txt";

        if fs::exists(TEST_FAVORITE_DB_PATH).unwrap() {
            fs::remove_file(TEST_FAVORITE_DB_PATH).unwrap();
        }

        let mut favorite = Favorite::new(TEST_FAVORITE_DB_PATH);

        const MUSIC1: &str = "music1";
        const MUSIC2: &str = "music2";
        const MUSIC3: &str = "music3";

        favorite.add(MUSIC1);
        favorite.add(MUSIC2);
        favorite.add(MUSIC3);

        let favorite_music_ids = favorite.get();
        println!("{:?}", favorite_music_ids);
        assert_eq!(favorite_music_ids.len(), 3);
        assert!(favorite_music_ids.contains(&String::from(MUSIC1)));
        assert!(favorite_music_ids.contains(&String::from(MUSIC2)));
        assert!(favorite_music_ids.contains(&String::from(MUSIC3)));

        favorite.remove(MUSIC2);

        let favorite_music_ids = favorite.get();
        println!("{:?}", favorite_music_ids);
        assert_eq!(favorite_music_ids.len(), 2);
        assert!(favorite_music_ids.contains(&String::from(MUSIC1)));
        assert!(favorite_music_ids.contains(&String::from(MUSIC3)));

        let favorite = Favorite::new(TEST_FAVORITE_DB_PATH);
        let favorite_music_ids = favorite.get();
        println!("{:?}", favorite_music_ids);
        assert_eq!(favorite_music_ids.len(), 2);
        assert!(favorite_music_ids.contains(&String::from(MUSIC1)));
        assert!(favorite_music_ids.contains(&String::from(MUSIC3)));
    }
}
