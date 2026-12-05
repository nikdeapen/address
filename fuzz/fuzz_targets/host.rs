#![no_main]

use address::ParseError::InvalidHost;
use address::{Domain, Host, HostRef, IPAddress, ParseError};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let ip: Option<Host> = IPAddress::parse(data).ok().map(IPAddress::to_host);
    let domain: Option<Host> = Domain::parse(data).ok().map(Domain::into_host);
    assert!(ip.is_none() || domain.is_none());

    let host: Result<Host, ParseError> = Host::parse(data);
    assert_eq!(host, ip.or(domain).ok_or(InvalidHost));

    let lowercase: bool = !data.iter().any(u8::is_ascii_uppercase);
    let host_ref: Option<HostRef> = HostRef::parse(data).ok();
    let expected: Option<Host> = host.clone().ok().filter(|host| host.is_ip() || lowercase);
    assert_eq!(host_ref.map(HostRef::to_host), expected);

    if let Ok(host) = host {
        let text: String = host.to_string();
        assert_eq!(Host::parse(text.as_bytes()), Ok(host));
    }
});
