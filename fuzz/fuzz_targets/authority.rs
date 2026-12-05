#![no_main]

use address::{Authority, AuthorityRef, Endpoint, SocketAddress};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let socket: Option<SocketAddress> = SocketAddress::parse(data).ok();
    let socket: Option<Authority> = socket.map(SocketAddress::to_authority);
    let endpoint: Option<Endpoint> = Endpoint::parse(data).ok();
    let endpoint: Option<Authority> = endpoint.map(Endpoint::into_authority);
    assert!(socket.is_none() || endpoint.is_none());

    let authority: Option<Authority> = Authority::parse(data).ok();
    assert_eq!(authority, socket.or(endpoint));

    let lowercase: bool = !data.iter().any(u8::is_ascii_uppercase);
    let authority_ref: Option<AuthorityRef> = AuthorityRef::parse(data).ok();
    let expected: Option<Authority> = authority
        .clone()
        .filter(|authority| authority.is_socket() || lowercase);
    assert_eq!(authority_ref.map(AuthorityRef::to_authority), expected);

    if let Some(authority) = authority {
        let text: String = authority.to_string();
        assert_eq!(Authority::parse(text.as_bytes()), Ok(authority));
    }
});
