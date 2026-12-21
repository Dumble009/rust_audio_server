use crate::Config;
use crate::database::{load_albums_table, load_artists_table, load_musics_table};
use crate::favorite::Favorite;
use crate::manifest::get_manifest_json;
use crate::types::{HttpMethod, HttpRequest};

use common_lib::search::Searcher;
use common_lib::url;
use data_type::{Album, Artist, Music};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::{self, canonicalize, read_dir};
use std::io;
use std::io::prelude::*;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::traffic_log::append_log;

struct Response {
    code: u32,
    message: String,
    content_type: String,
    content: Vec<u8>,
}

struct Time {
    hour: u64,
    min: u64,
    sec: u64,
    msec: u64,
}

fn usec_to_time(orig_usec: u64) -> Time {
    let msec = (orig_usec / 1000) % 1000;
    let sec = (orig_usec - msec * 1000) / 1000 / 1000 % 60;
    let min = (orig_usec - msec * 1000 - sec * 1000 * 1000) / 1000 / 1000 / 60 % 60;
    let hour = (orig_usec - msec * 1000 - sec * 1000 * 1000 - min * 60 * 1000 * 1000)
        / 1000
        / 1000
        / 60
        / 60;
    Time {
        hour,
        min,
        sec,
        msec,
    }
}

impl Time {
    fn as_string(&self) -> String {
        format!(
            "{:02}:{:02}:{:02}.{:03}Z",
            self.hour, self.min, self.sec, self.msec
        )
    }
}

fn shuffle_vector<T: Clone>(vec: &[T], seed: u64) -> Vec<T> {
    let mut ret_vec = Vec::new();

    // シード値を n で割ったあまり i を用いて i 番目の要素を選ぶ、というのを n を減らしながら n 回繰り返す
    // indices には、 i 番目の抽出で、どの要素が取り出されるかが記録される
    let len = vec.len() as u64;
    let mut indices = Vec::new();
    for i in 0..len {
        indices.push(seed % (len - i));
    }

    // indices[i] が元の配列で何番目のインデックスに相当するか計算する
    // 例えば元々5つの要素があり、最初にi=2、次にi=3の場合、2番目の要素を抽出した後の残り4要素の中で3番目の要素は末尾になるので、
    // indices[1] が 4 (元の配列の末尾)になるように補正する
    for i in 0..len {
        let index = indices[(len - 1 - i) as usize];
        for j in (len - i)..len {
            if indices[j as usize] >= index {
                indices[j as usize] += 1;
            }
        }
    }

    for index in indices {
        ret_vec.push(vec[index as usize].clone());
    }

    ret_vec
}

impl Response {
    fn new(code: u32, message: &str, content_type: &str, content: Vec<u8>) -> Self {
        Response {
            code,
            message: String::from(message),
            content_type: String::from(content_type),
            content,
        }
    }

    fn get_200(content_type: &str, content: Vec<u8>) -> Self {
        Response::new(200, "OK", content_type, content)
    }

    fn get_404() -> Self {
        Response::new(
            404,
            "Not Found",
            "text/plain",
            Vec::from("404 Not Found".as_bytes()),
        )
    }
}

struct ThumbnailPath {
    path: String,
    extension: String,
}

impl ThumbnailPath {
    fn new(path: String, extension: String) -> Self {
        ThumbnailPath { path, extension }
    }
}

fn get_thumbnails_table() -> io::Result<HashMap<String, ThumbnailPath>> {
    let mut thumbnails_table = HashMap::new();
    let thumbnails_paths = read_dir(THUMBNAILS_DIR)?;

    for entry in thumbnails_paths {
        let thumbnail_path = entry?.path();
        let thumbnail_id = thumbnail_path.file_prefix().unwrap();

        thumbnails_table.insert(
            String::from(thumbnail_id.to_str().unwrap()),
            ThumbnailPath::new(
                String::from(thumbnail_path.file_name().unwrap().to_str().unwrap()),
                String::from(thumbnail_path.extension().unwrap().to_str().unwrap()),
            ),
        );
    }

    Ok(thumbnails_table)
}

const MUSICS_DIR: &str = "musics";
const THUMBNAILS_DIR: &str = "thumbnails";
const PLAYLISTS_DIR: &str = "playlists";
const WEB_DIR: &str = "web";
const SEARCH_DIR: &str = "search";
const FAVORITE_DIR: &str = "favorite";
const MANIFEST_DIR: &str = "manifest";
const DEBUG_DIR: &str = "debug";

const ALBUMS_DB_PATH: &str = "web/data/albums.json";
const ARTISTS_DB_PATH: &str = "web/data/artists.json";
const MUSICS_DB_PATH: &str = "web/data/musics.json";
const FAVORITE_DB_PATH: &str = "web/data/favorite.txt";
const TRAFFIC_LOG_PATH: &str = "logs/traffic_log.txt";

const SEARCH_INDEX_FOR_MUSIC_NAME_PATH: &str = "./search_index/music_name.txt";
const SEARCH_INDEX_FOR_ALBUM_NAME_PATH: &str = "./search_index/album_name.txt";
const SEARCH_INDEX_FOR_ARTIST_NAME_PATH: &str = "./search_index/artist_name.txt";

const FAVORITE_PLAYLIST_ID: &str = "favorite";

pub struct Router {
    // サムネイルは曲の ID だけを使ってアクセスされるので、
    // 拡張子が含まれておらず url だけからファイルパスを解決できない。
    // 毎回探しに行かなくていいようにテーブルで覚えておく。
    thumbnails_table: HashMap<String, ThumbnailPath>,
    albums_table: HashMap<String, Album>,
    artists_table: HashMap<String, Artist>,
    musics_table: HashMap<String, Music>,
    albums_search: Searcher,
    artists_search: Searcher,
    musics_search: Searcher,
    favorite: Arc<Mutex<Favorite>>,
    config: Config,
}

type ResponseFunc<'a> = Box<dyn Fn(&HttpRequest) -> Response + 'a>;

impl Router {
    pub fn new(config: Config) -> Self {
        Router {
            thumbnails_table: get_thumbnails_table().unwrap(),
            albums_table: load_albums_table(ALBUMS_DB_PATH),
            artists_table: load_artists_table(ARTISTS_DB_PATH),
            musics_table: load_musics_table(MUSICS_DB_PATH),
            albums_search: Searcher::new(SEARCH_INDEX_FOR_ALBUM_NAME_PATH),
            artists_search: Searcher::new(SEARCH_INDEX_FOR_ARTIST_NAME_PATH),
            musics_search: Searcher::new(SEARCH_INDEX_FOR_MUSIC_NAME_PATH),
            favorite: Arc::new(Mutex::new(Favorite::new(FAVORITE_DB_PATH))),
            config: config,
        }
    }

    fn load_file(&self, root: &str, path: &str) -> Result<Vec<u8>, ()> {
        println!("root: {}, path: {}", root, path);
        let file_path =
            Path::new(root).join(path.trim_start_matches(format!("/{}/", root).as_str()));
        println!("requested path: {}", file_path.display());
        if !file_path.exists() {
            println!("File not found: {}", file_path.display());
            return Err(());
        }

        let abs_path = canonicalize(&file_path).unwrap();
        let root_abs_path = canonicalize(root).unwrap();
        if !abs_path.starts_with(&root_abs_path) {
            println!("Access to the file is denied: {}", abs_path.display());
            return Err(());
        }

        let mut file = std::fs::File::open(&file_path).unwrap();
        let mut contents = Vec::new();
        file.read_to_end(&mut contents).unwrap();

        Ok(contents)
    }

    fn musics(&self, request: &HttpRequest) -> Response {
        let res = self.load_file(MUSICS_DIR, &request.path);

        if let Ok(content) = res {
            let content_type = if request.path.ends_with(".ts") {
                "audio/aac"
            } else if request.path.ends_with(".m3u8") {
                "application/vnd.apple.mpegurl"
            } else {
                ""
            };

            if content_type.is_empty() {
                return Response::get_404();
            }

            Response::get_200(content_type, content)
        } else {
            Response::get_404()
        }
    }

    fn thumbnails(&self, request: &HttpRequest) -> Response {
        let id = request
            .path
            .trim_start_matches(&format!("/{}/", THUMBNAILS_DIR));
        let thumbnail_path = &self.thumbnails_table[id];
        let res = self.load_file(THUMBNAILS_DIR, &thumbnail_path.path);

        if let Ok(content) = res {
            let content_type = format!("image/{}", thumbnail_path.extension);

            Response::get_200(&content_type, content)
        } else {
            Response::get_404()
        }
    }

    fn playlists(&self, request: &HttpRequest) -> Response {
        let id = request
            .path
            .trim_start_matches(&format!("/{}/", PLAYLISTS_DIR))
            .trim_end_matches(".m3u8");

        let mut is_random = false;
        let mut seed = 0;
        let id = if id.starts_with("random-") {
            is_random = true;
            let seed_and_id: Vec<&str> = id.trim_start_matches("random-").split('-').collect();
            seed = seed_and_id[0].parse().unwrap();
            seed_and_id[1]
        } else {
            id
        };

        let music_ids = if let Some(album) = self.albums_table.get(id) {
            &album.music_ids
        } else if let Some(artist) = self.artists_table.get(id) {
            &artist.music_ids
        } else if id == FAVORITE_PLAYLIST_ID {
            &self.favorite.lock().unwrap().get().clone()
        } else {
            println!("There is no playlist id:{}", id);
            return Response::get_404();
        };

        let mut accumulated_usec = 0;
        let mut album_m3u8 = String::from(
            "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:10\n#EXT-X-MEDIA-SEQUENCE:0\n#EXT-X-PROGRAM-DATE-TIME:2020-01-01T00:00:00.000Z\n",
        );

        let music_ids = if is_random {
            &shuffle_vector(music_ids, seed)
        } else {
            music_ids
        };

        let mut is_first_music = true;
        for music_id in music_ids {
            let music = self.musics_table.get(music_id);

            // ランダム再生時はカラオケとラジオはスキップする
            if is_random {
                if let Some(music) = music {
                    let artist = self.artists_table.get(&music.artist_id);
                    if let Some(artist) = artist {
                        if artist.name == "カラオケ"
                            || artist.name == "ラジオ"
                            || artist.name == "ドラマ"
                        {
                            continue;
                        }
                    } else {
                        println!(
                            "Unknown artist found while shuffling a playlist. artist_id : {}",
                            music.artist_id
                        );
                    }
                } else {
                    println!(
                        "Unknown music found while shuffling a playlist. music_id : {}",
                        music_id
                    );
                }
            }

            println!("load m3u8 for music_id {}", music_id);
            let music_m3u8: Vec<String> = fs::read_to_string(format!("musics/{}.m3u8", music_id))
                .unwrap()
                .lines()
                .map(String::from)
                .collect();

            if is_first_music {
                is_first_music = false;
            } else {
                album_m3u8 += "#EXT-X-DISCONTINUITY\n";
            }

            // 最初の4行は m3u8 全体のメタタグなので無視する
            // 最後の2行も ENDLIST と空行なので無視する
            let line_count = music_m3u8.len();
            let mut duration_usec = 0;
            for line in &music_m3u8[4..line_count - 1] {
                if !line.starts_with('#') {
                    album_m3u8 += &self.config.address;
                    album_m3u8 += "/musics/";
                }
                if line.starts_with("#EXTINF:") {
                    let duration_str: Vec<&str> = line
                        .split(':')
                        .filter(|&x| !x.starts_with('#'))
                        .map(|x| x.trim_end_matches(','))
                        .collect();

                    let sec_usec: Vec<&str> = duration_str[0].split('.').collect();
                    let sec: u64 = sec_usec[0].parse().unwrap();
                    let usec: u64 = sec_usec[1].parse().unwrap();
                    duration_usec += sec * 1000 * 1000 + usec;
                }
                album_m3u8 += line;
                album_m3u8 += "\n";
            }

            let time_str = usec_to_time(accumulated_usec).as_string();
            album_m3u8 += &format!(
                "#EXT-X-DATERANGE:ID=\"{}\",START-DATE=\"2020-01-01T{}\",X-MUSIC-ID=\"{}\",X-DURATION-MSEC=\"{}\"\n",
                music_id,
                time_str,
                music_id,
                duration_usec / 1000
            );

            accumulated_usec += duration_usec;
        }

        album_m3u8 += "#EXT-X-ENDLIST\n";

        Response::get_200(
            "application/vnd.apple.mpegurl",
            album_m3u8.as_bytes().into(),
        )
    }

    fn web(&self, request: &HttpRequest) -> Response {
        let mut path = request.path.clone();
        // ルートへのアクセスは index.html にフォワードする
        if request.path == "/" {
            path = String::from("/index.html");
        }

        // web 以下へのアクセスでは /web/ が省略されているので、
        // 他とファイルパスの検索処理を共通化するために /web/ を補う
        path = format!("/{}{}", WEB_DIR, path.as_str());

        let res = self.load_file(WEB_DIR, &path);

        if let Ok(content) = res {
            // パスから拡張子を取得
            let ext_string =
                String::from(PathBuf::from(&path).extension().unwrap().to_str().unwrap());

            println!("extension: {}", ext_string);

            let content_type = match ext_string.as_str() {
                "html" => "text/html",
                "js" => "text/javascript",
                "json" => "text/json",
                "css" => "text/css",
                "svg" => "image/svg+xml",
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                _ => panic!(""),
            };

            Response::get_200(content_type, content)
        } else {
            Response::get_404()
        }
    }

    fn search(&self, request: &HttpRequest) -> Response {
        let encoded_query = request
            .path
            .trim_start_matches(format!("/{}/", SEARCH_DIR).as_str());
        let original_query = url::decode(encoded_query).unwrap();
        println!("search query = {}", original_query);

        let results = self.musics_search.search(&original_query);
        let mut music_ids_array_str = String::new();
        for (i, result) in results.iter().enumerate() {
            music_ids_array_str += &format!("\"{}\"", result);
            if i != results.len() - 1 {
                music_ids_array_str += ",";
            }
        }

        let results = self.albums_search.search(&original_query);
        let mut album_ids_array_str = String::new();
        for (i, result) in results.iter().enumerate() {
            album_ids_array_str += &format!("\"{}\"", result);
            if i != results.len() - 1 {
                album_ids_array_str += ",";
            }
        }

        let results = self.artists_search.search(&original_query);
        let mut artist_ids_array_str = String::new();
        for (i, result) in results.iter().enumerate() {
            artist_ids_array_str += &format!("\"{}\"", result);
            if i != results.len() - 1 {
                artist_ids_array_str += ",";
            }
        }

        let json = format!(
            r#"{{"musics":[{}], "albums":[{}], "artists":[{}]}}"#,
            music_ids_array_str, album_ids_array_str, artist_ids_array_str
        );
        let json_bytes = Vec::from(json.as_bytes());
        Response::get_200("text/json", json_bytes)
    }

    fn add_favorite(&self, music_id: &str) -> Response {
        self.favorite.lock().unwrap().add(music_id);
        Response::get_200("text/html", Vec::new())
    }

    fn remove_favorite(&self, music_id: &str) -> Response {
        self.favorite.lock().unwrap().remove(music_id);
        Response::get_200("text/html", Vec::new())
    }

    fn get_favorite(&self) -> Response {
        let favorite_music_ids = self.favorite.lock().unwrap().get().clone();

        let mut json = r#"{"music_ids":["#.to_string();

        for (i, music_id) in favorite_music_ids.iter().enumerate() {
            json += &format!("\"{}\"", music_id);
            if i != favorite_music_ids.len() - 1 {
                json += ",";
            }
        }

        json += "]}";

        Response::get_200("text/json", Vec::from(json.as_bytes()))
    }

    fn favorite(&self, request: &HttpRequest) -> Response {
        let music_id = request
            .path
            .trim_start_matches(&format!("/{}/", FAVORITE_DIR));
        match request.method {
            HttpMethod::Post => self.add_favorite(music_id),
            HttpMethod::Delete => self.remove_favorite(music_id),
            HttpMethod::Get => self.get_favorite(),
            _ => Response::get_404(),
        }
    }

    fn manifest(&self, _: &HttpRequest) -> Response {
        let manifest_json = get_manifest_json(&self.config);

        Response::get_200("text/json", manifest_json.as_bytes().into())
    }

    fn debug(&self, request: &HttpRequest) -> Response {
        println!("requested path: {}", request.path);
        Response::get_404()
    }

    pub fn route(&self, request: &HttpRequest, stream: &mut TcpStream) {
        let route_rules: &[(&str, ResponseFunc)] = &[
            (
                MUSICS_DIR,
                Box::new(|request| -> Response { self.musics(request) }),
            ),
            (
                THUMBNAILS_DIR,
                Box::new(|request| -> Response { self.thumbnails(request) }),
            ),
            (
                PLAYLISTS_DIR,
                Box::new(|request| -> Response { self.playlists(request) }),
            ),
            (
                SEARCH_DIR,
                Box::new(|request| -> Response { self.search(request) }),
            ),
            (
                FAVORITE_DIR,
                Box::new(|request| -> Response { self.favorite(request) }),
            ),
            (
                MANIFEST_DIR,
                Box::new(|request| -> Response { self.manifest(request) }),
            ),
            (
                DEBUG_DIR,
                Box::new(|request| -> Response { self.debug(request) }),
            ),
            ("", Box::new(|request| -> Response { self.web(request) })),
        ];

        for route_rule in route_rules {
            if request
                .path
                .starts_with(format!("/{}", route_rule.0).as_str())
            {
                let response = route_rule.1(request);

                let response_string = format!(
                    "HTTP/1.1 {} {}\r\n\
                    Content-Type: {}\r\n\
                    Content-Length: {}\r\n\r\n",
                    response.code,
                    response.message,
                    response.content_type,
                    response.content.len()
                );

                let total_bytes = response_string.as_bytes().len() + response.content.len();
                let duration_from_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                append_log(
                    TRAFFIC_LOG_PATH,
                    &request.path,
                    total_bytes as u64,
                    &duration_from_epoch,
                );

                stream.write_all(response_string.as_bytes()).unwrap();
                stream.write_all(&response.content).unwrap();

                break;
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn time_test() {
        let usec =
            (1 * 60 * 60 * 1000 * 1000 + 1 * 60 * 1000 * 1000 + 1 * 1000 * 1000 + 1 * 1000) + 50;
        let time = usec_to_time(usec);
        assert_eq!(time.hour, 1);
        assert_eq!(time.min, 1);
        assert_eq!(time.sec, 1);
        assert_eq!(time.msec, 1);

        let str = time.as_string();
        assert_eq!(str, "01:01:01.001Z");

        let msec = 0;
        let time = usec_to_time(msec);
        assert_eq!(time.hour, 0);
        assert_eq!(time.min, 0);
        assert_eq!(time.sec, 0);
        assert_eq!(time.msec, 0);

        let str = time.as_string();
        assert_eq!(str, "00:00:00.000Z");
    }

    #[test]
    fn shuffle_test() {
        let orig_vec = vec![0, 1, 2, 3, 4, 5, 6];
        let vec = shuffle_vector(&orig_vec, 999999999);

        assert_eq!(vec.len(), orig_vec.len());

        println!("{:?}", vec);

        for i in 0..vec.len() {
            assert!(0 <= vec[i] && vec[i] <= 6);
            for j in i + 1..vec.len() {
                assert_ne!(vec[i], vec[j]);
            }
        }
    }
}
