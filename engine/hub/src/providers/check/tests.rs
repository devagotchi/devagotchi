//! The check's signing and timing: AWS's published example signs as AWS says it does.

use super::*;

/// AWS's Signature Version 4 test suite, `get-vanilla`: a GET of `/` at
/// `example.amazonaws.com`, signed by the suite's example key at 2015-08-30 12:36:00 UTC.
#[test]
fn aws_s_example_request_signs_as_aws_says() {
    let signed = sigv4(&Sigv4 {
        method: "GET",
        url: "https://example.amazonaws.com/",
        body: "",
        access_key: "AKIDEXAMPLE",
        secret_key: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
        region: "us-east-1",
        service: "service",
        at: "20150830T123600Z",
    })
    .unwrap();
    assert_eq!(signed.date, "20150830T123600Z");
    assert_eq!(
        signed.authorization,
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, \
         SignedHeaders=host;x-amz-date, \
         Signature=5fa00fa31553b73ebf1942676e86291e8372ff2a2260956d9b8aae1d763fbf31"
    );
}

#[test]
fn a_request_s_time_is_written_as_aws_writes_it() {
    // 2015-08-30T12:36:00Z.
    assert_eq!(amz_date(1_440_938_160), "20150830T123600Z");
}

#[test]
fn query_parts_are_encoded_as_aws_signs_them() {
    assert_eq!(encode("a b/c~d"), "a%20b%2Fc~d");
    assert_eq!(encode("Version=2010-03-31"), "Version%3D2010-03-31");
}
