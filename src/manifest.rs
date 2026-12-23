use crate::config::Config;

// PWA 用のマニフェストを生成する処理

pub fn get_manifest_json(config: &Config) -> String {
    let json_string = format!(
        r#"{{
    "name": "{}",
    "icons":[
    {{
    "src":"imgs/favicon.png",
    "type":"image/png",
    "sizes":"512x512"
    }}
    ],
    "start_url":"/",
    "display":"standalone"
    }}"#,
        config.app_name
    );

    json_string
}

#[cfg(test)]
mod test {
    use super::*;
    use common_lib::json::JsonVal;
    use common_lib::json::parse;

    #[test]
    fn get_manifest_json_test() {
        let config = Config {
            address: String::from("address"),
            app_name: String::from("app_name"),
            allowed_ips: Vec::new(),
        };

        let json_string = get_manifest_json(&config);

        let root = parse(&json_string).tree;

        if let JsonVal::String(name) = root.get("name").unwrap() {
            assert_eq!("app_name", name);
        } else {
            assert!(false);
        }

        if let JsonVal::Array(icons) = root.get("icons").unwrap() {
            for icon in icons {
                if let JsonVal::Object(icon) = icon {
                    let icon = &icon.tree;
                    if let JsonVal::String(src) = icon.get("src").unwrap() {
                        assert_eq!("imgs/favicon.png", src);
                    } else {
                        assert!(false);
                    }

                    if let JsonVal::String(type_name) = icon.get("type").unwrap() {
                        assert_eq!("image/png", type_name);
                    } else {
                        assert!(false);
                    }

                    if let JsonVal::String(sizes) = icon.get("sizes").unwrap() {
                        assert_eq!("512x512", sizes);
                    } else {
                        assert!(false);
                    }
                }
            }
        }

        if let JsonVal::String(start_url) = root.get("start_url").unwrap() {
            assert_eq!("/", start_url);
        } else {
            assert!(false);
        }

        if let JsonVal::String(display) = root.get("display").unwrap() {
            assert_eq!("standalone", display);
        } else {
            assert!(false);
        }
    }
}
