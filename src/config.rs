use std::env;

pub struct Config {
    pub cnc_host: String,
    pub cnc_user: String,
    pub cnc_pass: String,
}

impl Config {
    pub fn from_env() -> Result<Self, env::VarError> {
        dotenv::dotenv().ok();

        Ok(Self {
            cnc_host: env::var("CNC_HOST").expect("CNC_HOST must be set"),
            cnc_user: env::var("CNC_USER").expect("CNC_USER must be set"),
            cnc_pass: env::var("CNC_PASS").expect("CNC_PASS must be set"),
        })
    }
}
