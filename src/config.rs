use std::env;

pub struct Config {
    pub grpc_endpoint: String,
}

impl Config{
    pub fn from_env()-> Self{
        dotenv::dotenv().ok();
        Self {
            grpc_endpoint: env::var("GRPC_ENDPOINT")
                .expect("GRPC_ENDPOINT is required"),
        }
    }
}