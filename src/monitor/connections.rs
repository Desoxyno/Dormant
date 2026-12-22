use crate::config::PROTECTED_PORTS;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum TcpState {
    Established = 0x01,
    SynSent = 0x02,
    SynRecv = 0x03,
    FinWait1 = 0x04,
    FinWait2 = 0x05,
    TimeWait = 0x06,
    Close = 0x07,
    CloseWait = 0x08,
    LastAck = 0x09,
    Listen = 0x0A,
    Closing = 0x0B,
    NewSynRecv = 0x0C,
}

const ACTIVE_STATES: &[u8] = &[
    TcpState::Established as u8,
    TcpState::SynSent as u8,
    TcpState::SynRecv as u8,
    TcpState::FinWait1 as u8,
    TcpState::FinWait2 as u8,
    TcpState::CloseWait as u8,
    TcpState::LastAck as u8,
    TcpState::Closing as u8,
    TcpState::NewSynRecv as u8,
];

pub struct TcpConnection {
    pub local_port: u16,
    pub remote_port: u16,
    pub state: u8,
}

pub fn parse_tcp_connections(content: &str) -> Result<Vec<TcpConnection>, Box<dyn std::error::Error>> {
    let parsed_content = content.lines().skip(1);
    let mut tcp_connections = vec![];

    for line in parsed_content {
        let line_hints: Vec<_> = line.split_whitespace().collect();

        if line_hints.len() < 4 {
            return Err("Invalid TCP connection format".into());
        }

        let full_local_address = line_hints[1];
        let (_, local_port) = full_local_address.split_once(":").ok_or("Invalid Address")?;

        let full_remote_address = line_hints[2];
        let (_, remote_port) = full_remote_address.split_once(":").ok_or("Invalid Address")?;

        let local_port = u16::from_str_radix(local_port, 16)?;
        let remote_port = u16::from_str_radix(remote_port, 16)?;

        let state = u8::from_str_radix(line_hints[3], 16)?;

        tcp_connections.push(TcpConnection {local_port, remote_port, state});
    }

    return Ok(tcp_connections);
}

pub fn get_tcp_connections() -> Result<Vec<TcpConnection>, Box<dyn std::error::Error>> {
    let tcp4 = std::fs::read_to_string("/proc/net/tcp")?;
    let tcp6 = std::fs::read_to_string("/proc/net/tcp6")?;

    let mut tcp4_parsed = parse_tcp_connections(&tcp4)?;
    let tcp6_parsed = parse_tcp_connections(&tcp6)?;

    tcp4_parsed.extend(tcp6_parsed);

    return Ok(tcp4_parsed);
}

pub fn has_active_connections(connections: &[TcpConnection]) -> bool {
    connections.iter().any(|connection| {
        PROTECTED_PORTS.contains(&connection.local_port)
            && ACTIVE_STATES.contains(&connection.state)
    })
}