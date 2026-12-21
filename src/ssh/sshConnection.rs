pub struct SshConnection {
    host: String,
    pass: String,
    username: String,
    port: u16,
}

pub struct SshConnectionSettings {
    host: String,
    pass: String,
    username: String,
    port: u16,
}


impl SshConnection {
    pub fn new(settings: SshConnectionSettings) -> Self {
        Self {
            host: settings.host,
            pass: settings.pass,
            port: settings.port,
            username: settings.username,
        }
    }

    pub fn print_settings(&self) {
        println!("{}", self.host);
        println!("{}", self.username);
        println!("{}", self.pass);
        println!("{}", self.port)
    }
}

impl SshConnectionSettings{
    pub fn new(host: String, pass: String, username: String, port: u16) -> Self {
        Self {
            host: host,
            pass: pass,
            port: port,
            username: username
        }
    }
}