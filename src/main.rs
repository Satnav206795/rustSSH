mod ssh;
mod file_loader;
use crate::file_loader::json_lookup as js;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let clients = file_loader::file::load_json("src/data/clients.json")?;

    let my_ssh_settings: ssh::sshConnection::SshConnectionSettings = ssh::sshConnection::SshConnectionSettings::new(
        js::to_string(&clients, vec!["pihole3b", "ip"]),
        js::to_string(&clients, vec!["pihole3b", "pass"]),
        js::to_string(&clients, vec!["pihole3b", "username"]),
        js::to_u16(&clients, vec!["pihole3b", "port"])
    );

    let my_ssh_connection = ssh::sshConnection::SshConnection::new(my_ssh_settings);

    my_ssh_connection.print_settings();

    Ok(())

}
