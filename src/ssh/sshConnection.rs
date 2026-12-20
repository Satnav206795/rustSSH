pub struct SshConnection {
    host: String,
    pass: String,
    port: u16,
}

impl SshConnection {
    pub fn new(host: String, pass: String, port: Option<u16>) -> Self{
        return Self {
            host,
            pass,
            port: port.unwrap_or(22)
        }
    }
}