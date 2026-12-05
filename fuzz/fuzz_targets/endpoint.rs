#![no_main]

use address::{Domain, Endpoint, EndpointRef};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let endpoint: Option<Endpoint> = Endpoint::parse(data).ok();
    assert_eq!(endpoint, model(data));

    let lowercase: bool = !data.iter().any(u8::is_ascii_uppercase);
    let endpoint_ref: Option<EndpointRef> = EndpointRef::parse(data).ok();
    let expected: Option<Endpoint> = endpoint.clone().filter(|_| lowercase);
    assert_eq!(endpoint_ref.map(EndpointRef::to_endpoint), expected);

    if let Some(endpoint) = endpoint {
        let text: String = endpoint.to_string();
        assert_eq!(Endpoint::parse(text.as_bytes()), Ok(endpoint));
    }
});

/// Parses the `data` by the documented rules: a domain, a colon & a decimal port.
fn model(data: &[u8]) -> Option<Endpoint> {
    let (name, port): (&str, &str) = std::str::from_utf8(data).ok()?.rsplit_once(':')?;
    let digits: bool = !port.is_empty() && port.bytes().all(|c| c.is_ascii_digit());
    let port: u16 = port.parse().ok().filter(|_| digits)?;
    Some(Domain::parse(name.as_bytes()).ok()?.into_endpoint(port))
}
