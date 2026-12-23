use common_lib::json::{self, JsonVal};
use std::fs;

pub struct Config {
    pub address: String,
    pub app_name: String,
    pub allowed_ips: Vec<String>,
}

impl Config {
    pub fn load_from_json(config_path: &str) -> Self {
        let json_str = fs::read_to_string(config_path).unwrap();

        let root = json::parse(&json_str).tree;

        if let JsonVal::String(address) = root.get("address").unwrap() {
            if let JsonVal::String(app_name) = root.get("app_name").unwrap() {
                if let JsonVal::Array(allowed_ips_array) = root.get("allowed_ips").unwrap() {
                    let mut allowed_ips = Vec::new();
                    for allowed_ip in allowed_ips_array {
                        if let JsonVal::String(ip) = allowed_ip {
                            allowed_ips.push(ip.clone());
                        }
                    }

                    return Config {
                        address: address.clone(),
                        app_name: app_name.clone(),
                        allowed_ips: allowed_ips,
                    };
                }
            }
        }

        panic!("config json is broken! config json string : {}", json_str);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn load_from_json_test() {
        let config = Config::load_from_json("./server_config_sample.json");

        assert_eq!("https://example-address.com", config.address);
        assert_eq!("RAS", config.app_name);
    }
}
