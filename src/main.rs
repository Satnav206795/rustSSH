mod ssh;

fn main() {
    let mut my_ssh_connection = ssh::sshConnection::SshConnection::new(String::from("192.168.1.82"),String::from("value"),Some(22));

    println!("Hello, world!");
}
