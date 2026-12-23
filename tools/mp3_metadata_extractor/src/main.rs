use common_lib::file::{glob_files, reset_dir};
use common_lib::hash::calc_hash;
use common_lib::search::Indexer;
use data_type::{Album, Artist, Music};

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{SystemTime, SystemTimeError};

const TUHMBNAILS_DIR: &str = "../../thumbnails";
const SEARCH_INDEX_DIR: &str = "../../search_index";
const SEARCH_INDEX_FOR_MUSIC_NAME: &str = "../../search_index/music_name.txt";
const SEARCH_INDEX_FOR_ALBUMS_NAME: &str = "../../search_index/album_name.txt";
const SEARCH_INDEX_FOR_ARTISTS_NAME: &str = "../../search_index/artist_name.txt";

fn syncsafe_to_u32(syncsafe: &[u8]) -> u32 {
    (syncsafe[0] as u32 & 0x7F) << 21
        | (syncsafe[1] as u32 & 0x7F) << 14
        | (syncsafe[2] as u32 & 0x7F) << 7
        | (syncsafe[3] as u32 & 0x7F)
}

// サムネイル用の APIC フレームの読み込みと保存
fn read_apic_and_save_thumbnail(apic_frame: &[u8], frame_size: usize, file_path_hash: u64) {
    // APIC フレームの中身
    // Text encoding      $xx
    // MIME type          <text string> $00
    // Picture type       $xx
    // Description        <text string according to encoding> $00 (00)
    // Picture data       <binary data>

    println!("start reading apic");

    let mut offset = 1; // Text encoding は読み飛ばす

    // MIME type のサイズを計算する。 NULL 文字含めた文字数に等しい
    let mut mime_type_size = 0;
    for i in 0..frame_size - offset {
        mime_type_size += 1;
        if apic_frame[offset + i] == 0x00 {
            break;
        }
    }
    let mime_type = std::str::from_utf8(&apic_frame[offset..offset + mime_type_size]).unwrap();
    println!("mime_type: {}", mime_type);
    if !mime_type.starts_with("image/") {
        panic!("invalid mime_type: {}", mime_type);
    }

    // mime_type の image/ の後に続く文字列から画像の拡張子を決める
    // 末尾の NULL 文字があると正しく文字列の比較ができないので trim する
    let mime_format = &mime_type[6..];
    let extension = match mime_format.trim_end_matches('\0') {
        "JPG" | "JPEG" | "jpg" | "jpeg" => "jpeg",
        "PNG" | "png" => "png",
        "TIFF" | "tiff" => "tiff",
        _ => panic!(
            "invalid mime_format: {}, as bytes: {:?}",
            mime_format,
            mime_format.as_bytes()
        ),
    };
    offset += mime_type_size;

    // picture type は無視する
    offset += 1;

    // description も読み飛ばす
    for _ in 0..frame_size - offset {
        if apic_frame[offset] == 0x00 {
            break;
        }
        offset += 1;
    }
    offset += 1; // NULL 文字分

    // 残りは画像本体なので、ファイルとして保存する
    let mut file = File::create(format!(
        "{}/{}.{}",
        TUHMBNAILS_DIR, file_path_hash, extension
    ))
    .unwrap();

    file.write_all(&apic_frame[offset..frame_size - offset])
        .unwrap();
}

fn read_tit2(tit2_frame: &[u8], frame_size: usize, music: &mut Music) {
    // TIT2 フレームの中身
    // Text encoding                $xx
    // Information                  <text string(s) according to encoding>
    // Information には曲のタイトルが書かれている
    println!("start reading tit2");

    let offset = 1; // Text encoding を読み飛ばす
    music.title = String::from(
        std::str::from_utf8(&tit2_frame[offset..frame_size])
            .unwrap()
            .trim_end_matches("\0"),
    );

    println!("music title: {}", music.title);
}

fn read_tpe1(tpe1_frame: &[u8], frame_size: usize, artist: &mut Artist) {
    // TPE1 フレームの中身
    // Text encoding                $xx
    // Information                  <text string(s) according to encoding>
    // Information にはメインアーティストの情報が書かれている
    println!("start reading tpe1");

    let offset = 1; // Text encoding を読み飛ばす
    artist.name = String::from(
        std::str::from_utf8(&tpe1_frame[offset..frame_size])
            .unwrap()
            .trim_end_matches("\0"),
    );
    artist.id = calc_hash(&artist.name).to_string();

    println!("music artist: {}", artist.name);
}

fn read_tpe2(tpe2_frame: &[u8], frame_size: usize, artist: &mut Artist) {
    // TPE2 フレームの中身
    // Text encoding                $xx
    // Information                  <text string(s) according to encoding>
    // Information にはアルバムアーティストの情報が書かれている
    println!("start reading tpe2");

    let offset = 1; // Text encoding を読み飛ばす
    artist.name = String::from(
        std::str::from_utf8(&tpe2_frame[offset..frame_size])
            .unwrap()
            .trim_end_matches("\0"),
    );
    artist.id = calc_hash(&artist.name).to_string();

    println!("album artist: {}", artist.name);
}

fn read_talb(talb_frame: &[u8], frame_size: usize, album: &mut Album) {
    // TALB フレームの中身
    // Text encoding                $xx
    // Information                  <text string(s) according to encoding>
    // Information にはアルバム名前の情報が書かれている
    println!("start reading talb");

    let offset = 1; // Text encoding を読み飛ばす
    let album_name = std::str::from_utf8(&talb_frame[offset..frame_size])
        .unwrap()
        .trim_end_matches("\0");
    album.title = String::from(album_name);
    album.id = calc_hash(album_name).to_string();

    println!("album name: {}", album_name);
}

fn read_trck(trck_frame: &[u8], frame_size: usize) -> usize {
    // TRCK フレームの中身
    // Text encoding                $xx
    // Information                  <text string(s) according to encoding>
    // Information にはアルバム内のトラック情報が書かれている
    // トラック情報は数字単体のテキストと、 1/10 のようにスラッシュで区切られるパターンがある
    println!("start reading trck");

    let offset = 1; // Text encoding を読み飛ばす
    let track_text: Vec<&str> = std::str::from_utf8(&trck_frame[offset..frame_size])
        .unwrap()
        .split("/")
        .collect();

    let track_number_text = track_text[0].trim_end_matches('\0');
    println!("music track number: {}", track_number_text);
    track_number_text.parse().unwrap()
}

fn extract_metadata(
    mp3_file: PathBuf,
    musics: &mut Vec<Music>,
    albums: &mut HashMap<u64, Album>,
    artists: &mut HashMap<u64, Artist>,
    non_thumbnail_musics: &mut Vec<String>,
) {
    // mp3 ファイルをバイナリとして一気に読み込み
    let mut file = File::open(&mp3_file).unwrap();
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).unwrap();

    // ファイル先頭の ID3 ヘッダは以下のつくりになっている。
    // このうち Tag Size 以外は読み飛ばす
    // Offset  Size  Description
    // --------------------------------
    // 0       3     "ID3"
    // 3       1     Version Major
    // 4       1     Version Revision
    // 5       1     Flags
    // 6       4     Tag Size
    let mut offset = 3 + 1 + 1 + 1;
    let tag_size = syncsafe_to_u32(&buf[offset..offset + 4]) as usize;
    offset += 4;

    let mp3_file_hash = calc_hash(mp3_file.to_str().unwrap());

    let mut music = Music::new();
    music.id = format!("{}", mp3_file_hash);
    let mut album = Album::new();
    let mut artist = Artist::new();
    let mut album_artist = Artist::new();
    let mut track_number = 1;
    let mut is_thumbnail_exists = false;
    loop {
        // ID3 フレームの先頭4バイトがフレーム種別を表す文字列になっている
        let frame_id = std::str::from_utf8(&buf[offset..offset + 4]).unwrap();
        offset += 4;
        let frame_size = syncsafe_to_u32(&buf[offset..offset + 4]) as usize;
        offset += 4;
        offset += 2; //2バイトのフラグがあるが、無視するので読み飛ばす

        let frame = &buf[offset..offset + frame_size];

        match frame_id {
            "APIC" => {
                read_apic_and_save_thumbnail(frame, frame_size, mp3_file_hash);
                is_thumbnail_exists = true;
            }
            "TIT2" => read_tit2(frame, frame_size, &mut music),
            "TPE1" => read_tpe1(frame, frame_size, &mut artist),
            "TPE2" => read_tpe2(frame, frame_size, &mut album_artist),
            "TALB" => read_talb(frame, frame_size, &mut album),
            "TRCK" => track_number = read_trck(frame, frame_size),
            _ => (),
        }

        offset += frame_size;

        if offset >= tag_size {
            break;
        }
    }

    if !is_thumbnail_exists {
        non_thumbnail_musics.push(String::from(mp3_file.to_str().unwrap()));
    }

    music.album_id = album.id.clone();
    music.artist_id = artist.id.clone();
    album.artist_id = album_artist.id.clone();

    // アルバム情報テーブルの更新
    if let std::collections::hash_map::Entry::Vacant(e) =
        albums.entry(music.album_id.parse().unwrap())
    {
        e.insert(Album::copy(&album)); // 後でアルバム情報を参照したいので、コピーする
    }
    let music_ids = &mut albums
        .get_mut(&music.album_id.parse().unwrap())
        .unwrap()
        .music_ids;

    track_number = std::cmp::min(track_number - 1, music_ids.len());
    music_ids.insert(track_number, music.id.clone());

    // 曲のアーティスト情報テーブルの更新
    if let std::collections::hash_map::Entry::Vacant(e) =
        artists.entry(music.artist_id.parse().unwrap())
    {
        e.insert(artist);
    }
    let music_ids = &mut artists
        .get_mut(&music.artist_id.parse().unwrap())
        .unwrap()
        .music_ids;

    music_ids.push(music.id.clone());

    // アルバムアーティスト情報テーブルの更新
    // アルバムアーティストは存在しないかもしれないので、存在する場合だけ更新する
    if !album_artist.id.is_empty() {
        if let std::collections::hash_map::Entry::Vacant(e) =
            artists.entry(album.artist_id.parse().unwrap())
        {
            e.insert(album_artist);
        }
        let music_ids = &mut artists
            .get_mut(&album.artist_id.parse().unwrap())
            .unwrap()
            .music_ids;

        let music_id = music.id.clone();
        if !music_ids.contains(&music_id) {
            music_ids.push(music.id.clone());
        }
    }

    musics.push(music);
}

// 処理時間の測定用の、目途となる地点の状態
struct CheckPoint {
    name: String,
    time: SystemTime,
}

impl CheckPoint {
    fn new(name: &str) -> Self {
        CheckPoint {
            name: String::from(name),
            time: SystemTime::now(),
        }
    }
}

fn main() {
    let mut checkpoints = Vec::new();
    checkpoints.push(CheckPoint::new("start"));

    // 作業用ディレクトリの作成
    reset_dir(TUHMBNAILS_DIR).unwrap();

    // 処理対象の mp3 ファイルの一覧を取得する。
    const ORIGINAL_MUSIC_DIR: &str = "../../original_musics";
    let mut mp3_files = Vec::new();
    glob_files(ORIGINAL_MUSIC_DIR, &mut mp3_files);

    let mut musics = Vec::new();
    let mut albums = HashMap::new();
    let mut artists = HashMap::new();
    let mut non_thumbnail_musics = Vec::new();

    // 各 mp3 ファイルを処理する
    for mp3_file in mp3_files {
        println!("process: {}", mp3_file.to_str().unwrap());
        if !mp3_file.to_str().unwrap().ends_with(".mp3") {
            println!("skip. it's not a mp3.");
            continue;
        }
        extract_metadata(
            mp3_file,
            &mut musics,
            &mut albums,
            &mut artists,
            &mut non_thumbnail_musics,
        );
    }

    checkpoints.push(CheckPoint::new("metadata extracted"));

    // 検索用のインデックスの作成
    if let Err(e) = reset_dir(SEARCH_INDEX_DIR) {
        panic!(
            "failed to reset dir {}. errorMessage {}",
            SEARCH_INDEX_DIR, e
        );
    }

    checkpoints.push(CheckPoint::new("index reset"));

    let mut indexer = Indexer::new(SEARCH_INDEX_FOR_MUSIC_NAME);
    for music in &musics {
        if let Err(e) = indexer.index(&music.title, &music.id) {
            panic!("failed to index music. {}", e);
        }
    }
    indexer.flush();

    checkpoints.push(CheckPoint::new("musics indexed"));

    let mut indexer = Indexer::new(SEARCH_INDEX_FOR_ALBUMS_NAME);
    for album in albums.values() {
        if let Err(e) = indexer.index(&album.title, &album.id) {
            panic!("failed to index album. {}", e);
        }
    }
    indexer.flush();

    checkpoints.push(CheckPoint::new("albums indexed"));

    let mut indexer = Indexer::new(SEARCH_INDEX_FOR_ARTISTS_NAME);
    for artist in artists.values() {
        if let Err(e) = indexer.index(&artist.name, &artist.id) {
            panic!("failed to index artist. {}", e);
        }
    }
    indexer.flush();

    checkpoints.push(CheckPoint::new("artists indexed"));

    // json に出力
    let json = Music::encode_musics_as_json(&musics);
    println!("musics json: {}", json);

    const DATA_DIR: &str = "../../web/data";
    let mut file = File::create(format!("{}/musics.json", DATA_DIR)).unwrap();
    file.write_all(json.as_bytes()).unwrap();

    checkpoints.push(CheckPoint::new("musics.json wrote"));

    let mut albums_vec = Vec::new();
    for album in albums.values() {
        albums_vec.push(Album::copy(album));
    }

    let json = Album::encode_albums_as_json(&albums_vec);
    println!("albums json: {}", json);

    let mut file = File::create(format!("{}/albums.json", DATA_DIR)).unwrap();
    file.write_all(json.as_bytes()).unwrap();

    checkpoints.push(CheckPoint::new("albums.json wrote"));

    let mut artists_vec = Vec::new();
    for artist in artists.values() {
        artists_vec.push(Artist::copy(artist));
    }

    let json = Artist::encode_artists_as_json(&artists_vec);
    println!("artists json: {}", json);

    let mut file = File::create(format!("{}/artists.json", DATA_DIR)).unwrap();
    file.write_all(json.as_bytes()).unwrap();

    checkpoints.push(CheckPoint::new("artists.json wrote"));

    print_result(&checkpoints, &musics, &albums_vec, &artists_vec).unwrap_or(());

    if non_thumbnail_musics.len() > 0 {
        println!("They don't have thumbnails!");
        for name in non_thumbnail_musics {
            println!("{}", name);
        }
    }
}

fn print_result(
    checkpoints: &Vec<CheckPoint>,
    musics: &Vec<Music>,
    albums: &Vec<Album>,
    artists: &Vec<Artist>,
) -> Result<(), SystemTimeError> {
    let len = checkpoints.len();

    println!(
        "processed: {} musics, {} albums, {} artists",
        musics.len(),
        albums.len(),
        artists.len()
    );

    for i in 1..len {
        let checkpoint = &checkpoints[i];
        let last_checkpoint = &checkpoints[i - 1];

        let duration = checkpoint
            .time
            .duration_since(last_checkpoint.time)?
            .as_millis();

        println!("{} : {} ms", checkpoint.name, duration);
    }

    Ok(())
}
