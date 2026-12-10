use super::{Kind, kind_of, next_hop};
use crate::builtin::web::guard::Refusal;
use url::Url;

#[test]
fn a_redirect_to_a_private_address_is_refused() {
    let start = Url::parse("https://example.org/a/b").unwrap();
    assert_eq!(
        next_hop(&start, "/c").unwrap().as_str(),
        "https://example.org/c"
    );
    assert_eq!(
        next_hop(&start, "http://169.254.169.254/latest"),
        Err(Refusal::Private)
    );
    assert_eq!(
        next_hop(&start, "http://[::1]:8080/"),
        Err(Refusal::Private)
    );
    assert_eq!(next_hop(&start, "file:///etc/passwd"), Err(Refusal::Scheme));
}

#[test]
fn only_text_content_types_are_read() {
    assert_eq!(kind_of(Some("text/html; charset=utf-8")), Some(Kind::Html));
    assert_eq!(kind_of(Some("application/json")), Some(Kind::Text));
    assert_eq!(kind_of(Some("image/png")), None);
    assert_eq!(kind_of(Some("application/octet-stream")), None);
}
