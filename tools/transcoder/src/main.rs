use common_lib::file::glob_files;
use common_lib::hash::calc_hash;

use std::fs;
use std::process::Command;
use std::time::SystemTime;

fn main() {
    // 作業用ディレクトリの作成
    const MUSICS_DIR: &str = "../../musics";

    // 処理対象のオーディオファイルの一覧を取得する
    const ORIGINAL_MUSIC_DIR: &str = "../../original_musics";
    let mut original_files = Vec::new();
    glob_files(ORIGINAL_MUSIC_DIR, &mut original_files);

    const THREAD_COUNT: usize = 4;

    println!("start running...");

    let start_time = SystemTime::now();

    let mut handles = Vec::new();
    for i in 0..THREAD_COUNT {
        let original_files: Vec<String> = original_files
            .iter()
            .enumerate()
            .filter(|&(j, _)| j % THREAD_COUNT == i)
            .map(|(_, original_file)| String::from(original_file.to_str().unwrap()))
            .collect();

        let handle = std::thread::spawn(move || {
            for original_file in original_files {
                if !original_file.ends_with(".mp3") {
                    println!("skip. It's not a mp3. {}", original_file);
                    continue;
                }
                // mp3 から ts に変換
                let hash = calc_hash(&original_file);
                let path = format!("{}/{}", MUSICS_DIR, hash);

                if fs::exists(&path).unwrap() {
                    println!("skip {}", original_file);
                    continue;
                }

                fs::create_dir(&path).unwrap();
                let _status = Command::new("bin/ffmpeg")
                    .args([
                        "-i",
                        &original_file,
                        "-vn",
                        "-c:a",
                        "aac",
                        "-b:a",
                        "128k",
                        "-f",
                        "hls",
                        "-hls_time",
                        "10",
                        "-hls_list_size",
                        "0",
                        "-hls_segment_filename",
                        &format!("{}/{}/{}_%03d.ts", MUSICS_DIR, hash, hash),
                        &format!("{}/{}.m3u8", MUSICS_DIR, hash),
                    ])
                    .status()
                    .expect("failed to execute process");

                // m3u8 のパスを修正する
                let m3u8_path = format!("{}/{}.m3u8", MUSICS_DIR, hash);
                let m3u8_lines = fs::read_to_string(&m3u8_path).unwrap();
                let m3u8_lines = m3u8_lines.lines();
                let mut new_m3u8_lines = String::new();
                for line in m3u8_lines {
                    if line.starts_with(format!("{}", hash).as_str()) {
                        let new_line = format!("{}/{}", hash, line);
                        new_m3u8_lines += format!("{}\r\n", new_line).as_str();
                    } else {
                        new_m3u8_lines += format!("{}\r\n", line).as_str();
                    }
                }
                fs::write(&m3u8_path, new_m3u8_lines).unwrap();
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let duration = SystemTime::now()
        .duration_since(start_time)
        .unwrap()
        .as_millis();

    println!("thread_count: {}, duration: {} ms", THREAD_COUNT, duration);
}
