use std::env;

pub fn expect_env_var(name: &str) -> String {
    env::var(name).expect(format!("{name} not set in .env file").as_str())
}
