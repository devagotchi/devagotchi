//! RSA keys: a key smaller than 2048 bits or larger than 8192 is refused when it is registered,
//! not at every sign-in after.

use super::*;

/// A 1024-bit RSA public key (SubjectPublicKeyInfo), made once with OpenSSL: too small to
/// accept, and refused when it is registered rather than at every sign-in after.
const RSA_1024_SPKI: &str = "30819f300d06092a864886f70d010101050003818d0030818902818100bcd52027e8f0772a3aaeed709aa9c3f53dc8d3\
fb632fc6ad40ecb3b47f375ba4bd2a3719c9e4800d0cfbf5c0f44a701f5341ab4d6ea1eabdd40c3d8f59a0b2dcdede5c\
bf958c8148c6fb5ee20ba188b959b09653e2c5237dcae4c3899e8d1cb8b188e8c50bd8965c0807e466ff8cea34de074e\
cc4d1221c95d4c4ed1b811b7d10203010001";

#[test]
fn rsa_keys_must_be_2048_to_8192_bits_when_registered() {
    let phone = Authenticator::new(Alg::Es256);
    let challenge = [6u8; 32];
    let mut sent = phone.register(&challenge);
    sent.alg = Alg::Rs256.cose();
    sent.public_key = hex::decode(RSA_1024_SPKI).unwrap();
    assert_eq!(
        verify_registration(rp(), &challenge, sent.registration()),
        Err(Refusal("rsa key size"))
    );
    // A 2048-bit key is the smallest accepted.
    let rsa = Authenticator::new(Alg::Rs256);
    assert!(verify_registration(rp(), &challenge, rsa.register(&challenge).registration()).is_ok());
    // 8200 bits: over the largest accepted.
    sent.public_key = rsa_spki(8200);
    assert_eq!(
        verify_registration(rp(), &challenge, sent.registration()),
        Err(Refusal("rsa key size"))
    );
}

/// An RSA public key of `bits` bits as SubjectPublicKeyInfo: an odd modulus with its top
/// bit set, exponent 65537. Built by hand, since no library here makes keys over 8192 bits.
fn rsa_spki(bits: usize) -> Vec<u8> {
    fn der(tag: u8, body: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        let length = body.len();
        if length < 0x80 {
            out.push(length as u8);
        } else {
            let bytes: Vec<u8> = length
                .to_be_bytes()
                .into_iter()
                .skip_while(|b| *b == 0)
                .collect();
            out.push(0x80 | bytes.len() as u8);
            out.extend(bytes);
        }
        out.extend_from_slice(body);
        out
    }
    let mut modulus = vec![0u8; bits / 8];
    modulus[0] = 0x80;
    *modulus.last_mut().unwrap() = 0x01;
    let mut n = vec![0u8]; // a leading zero keeps the INTEGER positive
    n.extend(modulus);
    let key = der(
        0x30,
        &[der(0x02, &n), der(0x02, &[0x01, 0x00, 0x01])].concat(),
    );
    let algorithm = der(
        0x30,
        &[
            der(
                0x06,
                &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01],
            ),
            vec![0x05, 0x00],
        ]
        .concat(),
    );
    let mut bit_string = vec![0u8];
    bit_string.extend(key);
    der(0x30, &[algorithm, der(0x03, &bit_string)].concat())
}
