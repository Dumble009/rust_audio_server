use std::fs;
use std::io::Write;
use std::path;

pub fn glob_files(path: &str, files: &mut Vec<path::PathBuf>) {
    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            glob_files(path.to_str().unwrap(), files);
        } else {
            files.push(path);
        }
    }
}

pub fn reset_dir(path: &str) -> std::io::Result<()> {
    if fs::exists(path)? {
        fs::remove_dir_all(path)?;
    }

    fs::create_dir_all(path)
}

pub fn create_if_not_exist(path: &str) -> std::io::Result<()> {
    if fs::exists(path)? {
        return Ok(());
    }

    fs::create_dir_all(path)
}

// ファイルの末尾に line を新たな行として追加する。 line の後には \n が挿入されるので、
// 必ず末尾に空行が存在する。
// 指定された path にファイルが存在していない場合、新たに作成される。
pub fn append_line(path: &str, line: &str) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    file.write_all(line.as_bytes())?;
    file.write_all(b"\n")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::path::PathBuf;

    #[test]
    fn glob_test() {
        const TEST_DIR_PATH: &str = "./glob_test_dir";
        reset_dir(TEST_DIR_PATH).unwrap();

        let path1 = format!("{}/test_file1.txt", TEST_DIR_PATH);
        let path2 = format!("{}/test_file2.txt", TEST_DIR_PATH);
        let path3 = format!("{}/test_file3.txt", TEST_DIR_PATH);
        File::create(&path1).unwrap();
        File::create(&path2).unwrap();
        File::create(&path3).unwrap();

        let mut files = Vec::new();
        glob_files(TEST_DIR_PATH, &mut files);
        assert_eq!(files.len(), 3);
        assert!(files.contains(&PathBuf::from(&path1)));
        assert!(files.contains(&PathBuf::from(&path2)));
        assert!(files.contains(&PathBuf::from(&path3)));

        let res = reset_dir(TEST_DIR_PATH);
        assert!(res.is_ok());

        fs::remove_dir_all(TEST_DIR_PATH).unwrap();
    }

    #[test]
    fn create_if_not_exist_test() {
        const TEST_DIR_PATH: &str = "./create_if_not_exist_test_dir";
        if fs::exists(TEST_DIR_PATH).unwrap() {
            fs::remove_dir_all(TEST_DIR_PATH).unwrap();
        }
        assert!(!fs::exists(TEST_DIR_PATH).unwrap());
        let res = create_if_not_exist(TEST_DIR_PATH);
        assert!(res.is_ok());

        assert!(fs::exists(TEST_DIR_PATH).unwrap());
        let res = create_if_not_exist(TEST_DIR_PATH);
        assert!(res.is_ok());

        fs::remove_dir_all(TEST_DIR_PATH).unwrap();
    }

    #[test]
    fn append_line_test() {
        const TEST_DIR_PATH: &str = "./append_line_test_dir";
        let res = reset_dir(TEST_DIR_PATH);
        assert!(res.is_ok());

        let file_path = format!("{}/file", TEST_DIR_PATH);
        assert!(!fs::exists(&file_path).unwrap());
        let res = append_line(&file_path, "line1");
        assert!(res.is_ok());
        assert!(fs::exists(&file_path).unwrap());

        let res = append_line(&file_path, "line2");
        assert!(res.is_ok());

        let content = fs::read_to_string(file_path).unwrap();
        assert_eq!("line1\nline2\n", content);

        fs::remove_dir_all(TEST_DIR_PATH).unwrap();
    }
}
