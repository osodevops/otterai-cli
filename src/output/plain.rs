#[allow(dead_code)]
pub fn print_kv(pairs: &[(&str, &str)]) {
    for (key, value) in pairs {
        println!("{key}: {value}");
    }
}
