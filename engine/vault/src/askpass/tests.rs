use std::io::{Read, Write};
use std::net::TcpStream;

use zeroize::Zeroizing;

use super::{Channel, Scrubber, ask, password_prompt, run, signs_in};

const VALUE: &str = "s3cret-Pass-word";

#[test]
fn only_a_password_prompt_is_answered() {
    for asked in [
        "deploy@203.0.113.5's password: ",
        "(root@vm140) Password: ",
        "Password:",
    ] {
        assert!(password_prompt(asked), "{asked:?}");
    }
    for not in [
        "Enter passphrase for key '/home/pat/.ssh/id_ed25519': ",
        "Are you sure you want to continue connecting (yes/no/[fingerprint])? ",
        "New password: ",
        "Verification code: ",
    ] {
        assert!(!password_prompt(not), "{not:?}");
    }
}

#[test]
fn only_ssh_and_scp_are_given_a_password() {
    for program in ["ssh", "scp", "/usr/bin/ssh", "SCP.EXE"] {
        assert!(signs_in(program.as_ref()), "{program}");
    }
    // A Windows path is one only where its separators are.
    #[cfg(windows)]
    assert!(signs_in(r"C:\Windows\System32\OpenSSH\ssh.exe".as_ref()));
    for program in ["sh", "sshpass", "bash", "cmd.exe", "ssh-keygen"] {
        assert!(!signs_in(program.as_ref()), "{program}");
    }
    let refused = run(
        "helper".as_ref(),
        "sh".as_ref(),
        &[],
        Zeroizing::new(VALUE.to_string()),
    )
    .unwrap_err();
    assert!(refused.to_string().contains("not ssh or scp"), "{refused}");
}

#[test]
fn the_channel_answers_its_token_once_and_says_no_value_in_its_address() {
    let channel = Channel::open(Zeroizing::new(VALUE.to_string()), 1).unwrap();
    let address = channel.address().to_string();
    assert!(address.starts_with("127.0.0.1:"), "{address}");
    assert!(!address.contains(VALUE));
    assert_eq!(
        ask(&address, "pat@vm140's password: ").unwrap().as_str(),
        VALUE
    );
    assert_eq!(channel.answered(), 1);
    let spent = ask(&address, "pat@vm140's password: ").unwrap_err();
    assert!(spent.contains("spent"), "{spent}");
    // Another token, or a passphrase: nothing.
    let (at, _) = address.split_once('/').unwrap();
    let wrong = ask(
        &format!("{at}/{}", "0".repeat(64)),
        "pat@vm140's password: ",
    )
    .unwrap_err();
    assert!(wrong.contains("token"), "{wrong}");
    let asked = ask(&address, "Enter passphrase for key: ").unwrap_err();
    assert!(asked.contains("other than the password"), "{asked}");
    assert!(
        ask("203.0.113.5:22/abc", "password:")
            .unwrap_err()
            .contains("this computer")
    );
}

#[test]
fn the_channel_itself_refuses_a_prompt_that_is_not_for_the_password() {
    let channel = Channel::open(Zeroizing::new(VALUE.to_string()), 1).unwrap();
    let (at, token) = channel.address().split_once('/').unwrap();
    let mut stream = TcpStream::connect(at).unwrap();
    stream
        .write_all(
            format!("{token}\nAre you sure you want to continue connecting (yes/no)?").as_bytes(),
        )
        .unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("no\n"), "{answer}");
    assert!(!answer.contains(VALUE));
    assert_eq!(
        ask(channel.address(), "pat@vm140's password: ")
            .unwrap()
            .as_str(),
        VALUE,
        "a refused question spends no answer"
    );
}

#[test]
fn a_dropped_channel_answers_no_more() {
    let channel = Channel::open(Zeroizing::new(VALUE.to_string()), 1).unwrap();
    let address = channel.address().to_string();
    drop(channel);
    assert!(ask(&address, "pat@vm140's password: ").is_err());
}

#[test]
fn the_value_is_taken_out_of_a_stream_wherever_the_reads_split_it() {
    let text = format!("before {VALUE} middle {VALUE}{VALUE} after {}", &VALUE[..5]);
    let want = format!(
        "before [removed] middle [removed][removed] after {}",
        &VALUE[..5]
    );
    for size in 1..=text.len() {
        let mut scrubber = Scrubber::new(VALUE);
        let mut out = Vec::new();
        for chunk in text.as_bytes().chunks(size) {
            out.extend(scrubber.push(chunk));
        }
        out.extend(scrubber.finish());
        assert_eq!(String::from_utf8(out).unwrap(), want, "reads of {size}");
    }
    let mut plain = Scrubber::new(VALUE);
    let mut out = plain.push(b"nothing secret here\n");
    out.extend(plain.finish());
    assert_eq!(out, b"nothing secret here\n");
}
