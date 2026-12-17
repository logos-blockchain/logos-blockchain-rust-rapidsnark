//! Rust bindings for rapidsnark proving.
//!
//! The libraries are downloaded at build time from a pinned GitHub release, and
//! checked against a pinned SHA-256 checksum. `static-rapidsnark` builds for
//! Linux, macOS and Windows use the [Logos rapidsnark fork]'s release, and all
//! other builds use the upstream [iden3/rapidsnark] release. Prebuilt libraries
//! cover:
//! - aarch64-apple-ios
//! - aarch64-apple-ios-sim
//! - aarch64-apple-darwin
//! - x86_64-apple-darwin
//! - aarch64-linux-android
//! - x86_64-linux-android
//! - x86_64 linux
//! - arm64 linux
//!
//! Upstream publishes no x86_64 build of `libfr.a` and `libfq.a` for the iOS
//! simulator, so `x86_64-apple-ios` requires libraries supplied through
//! `RAPIDSNARK_LIB_DIR`.
//!
//! A target outside that list falls back to the generic build for its
//! architecture, which may not link. Compiling for aarch64-linux-generic, for
//! instance, falls back to the arm64 Linux build.
//!
//! Two environment variables control where the libraries come from:
//! - `RAPIDSNARK_LIB_DIR` links `librapidsnark.a`, `libfr.a`, `libfq.a` and
//!   `libgmp.a` out of a directory you provide, skipping the download.
//! - `RAPIDSNARK_DOWNLOAD_BASE_URL` fetches the pinned assets from a mirror
//!   rather than from GitHub.
//!
//! [iden3/rapidsnark]: https://github.com/iden3/rapidsnark
//! [Logos rapidsnark fork]: https://github.com/logos-blockchain/logos-blockchain-rapidsnark
//!

use std::collections::HashMap;
use std::ffi::{c_char, c_ulong, c_ulonglong, c_void, CString};
use std::str::FromStr;

use anyhow::Result;
use num_bigint::BigInt;

/// A function that converts named inputs to a full witness. This should be generated using e.g.
/// [rust-witness](https://crates.io/crates/rust-witness).
pub type WtnsFn = fn(HashMap<String, Vec<BigInt>>) -> Vec<BigInt>;

/// A structure representing a proof and public signals.
#[derive(Debug)]
pub struct ProofResult {
    pub proof: String,
    pub public_signals: String,
}

const PROVER_OK: i32 = 0;
const PROVER_ERROR_SHORT_BUFFER: i32 = 2;

const VERIFIER_VALID_PROOF: i32 = 0;
const VERIFIER_INVALID_PROOF: i32 = 1;

/// Size of the buffers rapidsnark writes its error messages to.
const ERROR_MSG_SIZE: usize = 256;

extern "C" {
    pub fn groth16_public_size_for_zkey_buf(
        zkey_buffer: *const c_void,
        zkey_size: c_ulonglong,
        public_size: *mut c_ulonglong,
        error_msg: *mut c_char,
        error_msg_maxsize: c_ulonglong,
    ) -> i32;

    pub fn groth16_public_size_for_zkey_file(
        zkey_file_path: *const c_char,
        public_size: *mut c_ulonglong,
        error_msg: *mut c_char,
        error_msg_maxsize: c_ulonglong,
    ) -> i32;

    pub fn groth16_proof_size(proof_size: *mut c_ulonglong);

    pub fn groth16_prover(
        zkey_buffer: *const c_void,
        zkey_size: c_ulonglong,
        wtns_buffer: *const c_void,
        wtns_size: c_ulonglong,
        proof_buffer: *mut c_char,
        proof_size: *mut c_ulonglong,
        public_buffer: *mut c_char,
        public_size: *mut c_ulonglong,
        error_msg: *mut c_char,
        error_msg_maxsize: c_ulonglong,
    ) -> i32;

    pub fn groth16_prover_zkey_file(
        zkey_file_path: *const std::os::raw::c_char,
        wtns_buffer: *const std::os::raw::c_void,
        wtns_size: c_ulonglong,
        proof_buffer: *mut std::os::raw::c_char,
        proof_size: *mut c_ulonglong,
        public_buffer: *mut std::os::raw::c_char,
        public_size: *mut c_ulonglong,
        error_msg: *mut std::os::raw::c_char,
        error_msg_maxsize: c_ulonglong,
    ) -> i32;

    pub fn groth16_verify(
        proof: *const std::os::raw::c_char,
        inputs: *const std::os::raw::c_char,
        verification_key: *const std::os::raw::c_char,
        error_msg: *mut std::os::raw::c_char,
        error_msg_maxsize: std::ffi::c_ulong,
    ) -> i32;
}

use num_traits::ops::bytes::ToBytes;
use std::io::{self};

/// Parse bigints to `wtns` format.<br/>
/// Reference: [witnesscalc/src/witnesscalc.cpp](https://github.com/0xPolygonID/witnesscalc/blob/4a789880727aa0df50f1c4ef78ec295f5a30a15e/src/witnesscalc.cpp)
pub fn parse_bigints_to_witness(bigints: Vec<BigInt>) -> io::Result<Vec<u8>> {
    let mut buffer = Vec::new();
    let version: u32 = 2;
    let n_sections: u32 = 2;
    let n8: u32 = 32;
    let q = BigInt::from_str(
        "21888242871839275222246405745257275088548364400416034343698204186575808495617",
    )
    .unwrap();
    let n_witness_values: u32 = bigints.len() as u32;

    // Write the format bytes (4 bytes)
    let wtns_format = "wtns".as_bytes();
    buffer.extend_from_slice(wtns_format);

    // Write version (4 bytes)
    buffer.extend_from_slice(&version.to_le_bytes());

    // Write number of sections (4 bytes)
    buffer.extend_from_slice(&n_sections.to_le_bytes());

    // Iterate through sections to write the data
    // Section 1 (Field parameters)
    let section_id_1: u32 = 1;
    let section_length_1: u64 = 8 + n8 as u64;
    buffer.extend_from_slice(&section_id_1.to_le_bytes());
    buffer.extend_from_slice(&section_length_1.to_le_bytes());

    // Write n8 (4 bytes), q (32 bytes), and n_witness_values (4 bytes)
    buffer.extend_from_slice(&n8.to_le_bytes());
    buffer.extend_from_slice(&q.to_signed_bytes_le());
    buffer.extend_from_slice(&n_witness_values.to_le_bytes());

    // Section 2 (Witness data)
    let section_id_2: u32 = 2;
    let section_length_2: u64 = bigints.len() as u64 * n8 as u64; // Witness data size
    buffer.extend_from_slice(&section_id_2.to_le_bytes());
    buffer.extend_from_slice(&section_length_2.to_le_bytes());

    // Write the witness data (each BigInt to n8 bytes)
    for bigint in bigints {
        let mut bytes = bigint.to_le_bytes();
        bytes.resize(n8 as usize, 0); // Ensure each BigInt is padded to n8 bytes
        buffer.extend_from_slice(&bytes);
    }

    // Return the buffer containing the complete witness data
    Ok(buffer)
}

fn error_message(error_msg: &[u8]) -> String {
    let end = error_msg
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(error_msg.len());
    String::from_utf8_lossy(&error_msg[..end]).into_owned()
}

fn buffer_len(size: c_ulonglong, name: &str) -> Result<usize> {
    usize::try_from(size).map_err(|_| anyhow::anyhow!("{name} buffer size is too large"))
}

fn buffer_len_with_null(size: c_ulonglong, name: &str) -> Result<usize> {
    let size = size
        .checked_add(1)
        .ok_or_else(|| anyhow::anyhow!("{name} buffer size overflowed"))?;
    buffer_len(size, name)
}

fn output_string(name: &str, buffer: &[u8], size: c_ulonglong) -> Result<String> {
    let size = buffer_len(size, name)?;
    if size > buffer.len() {
        return Err(anyhow::anyhow!(
            "{name} output size {size} exceeds buffer size {}",
            buffer.len()
        ));
    }
    String::from_utf8(buffer[..size].to_vec())
        .map_err(|err| anyhow::anyhow!("{name} output is not valid UTF-8: {err}"))
}

fn c_string(name: &str, value: &str) -> Result<CString> {
    CString::new(value).map_err(|_| anyhow::anyhow!("{name} contains a NUL byte"))
}

/// Asks rapidsnark, through `query`, how large the public signals buffer must be.
fn public_size_with(query: impl FnOnce(&mut c_ulonglong, &mut [u8]) -> i32) -> Result<c_ulonglong> {
    let mut public_size: c_ulonglong = 0;
    let mut error_msg = vec![0u8; ERROR_MSG_SIZE];
    if query(&mut public_size, &mut error_msg) != PROVER_OK {
        return Err(anyhow::anyhow!(
            "Public signal buffer size calculation failed: {}",
            error_message(&error_msg)
        ));
    }
    Ok(public_size)
}

/// Checks that the public signals size is not larger than the zkey size.
///
/// Call this before allocating the buffer: a huge allocation could abort the process.
///
/// # Errors
///
/// Returns an error if `public_size` is larger than `zkey_size`: the zkey is corrupt.
fn check_public_size(public_size: c_ulonglong, zkey_size: c_ulonglong) -> Result<()> {
    if public_size > zkey_size {
        return Err(anyhow::anyhow!(
            "Invalid zkey: its public signals need {public_size} bytes, but the zkey has only {zkey_size}"
        ));
    }
    Ok(())
}

/// Runs a rapidsnark prover through `prove`, with buffers sized for a proof and
/// for `public_size` bytes of public signals. If rapidsnark reports that they are
/// too small, grows them to the sizes it asks for and runs it once more.
///
/// `prove` gets the proof buffer and its size, the public signals buffer and its
/// size, and the error message buffer, and returns rapidsnark's status code.
fn prove_with<F>(public_size: c_ulonglong, mut prove: F) -> Result<ProofResult>
where
    F: FnMut(&mut [u8], &mut c_ulonglong, &mut [u8], &mut c_ulonglong, &mut [u8]) -> i32,
{
    let mut proof_size: c_ulonglong = 0;
    unsafe { groth16_proof_size(&mut proof_size) };

    let mut proof_buffer = vec![0u8; buffer_len_with_null(proof_size, "proof")?];
    let mut public_buffer = vec![0u8; buffer_len_with_null(public_size, "public signals")?];
    let mut error_msg = vec![0u8; ERROR_MSG_SIZE];

    let mut proof_output_size = proof_buffer.len() as c_ulonglong;
    let mut public_output_size = public_buffer.len() as c_ulonglong;
    let mut result = prove(
        &mut proof_buffer,
        &mut proof_output_size,
        &mut public_buffer,
        &mut public_output_size,
        &mut error_msg,
    );

    if result == PROVER_ERROR_SHORT_BUFFER {
        proof_buffer.resize(buffer_len_with_null(proof_output_size, "proof")?, 0);
        public_buffer.resize(
            buffer_len_with_null(public_output_size, "public signals")?,
            0,
        );
        proof_output_size = proof_buffer.len() as c_ulonglong;
        public_output_size = public_buffer.len() as c_ulonglong;
        error_msg.fill(0);

        result = prove(
            &mut proof_buffer,
            &mut proof_output_size,
            &mut public_buffer,
            &mut public_output_size,
            &mut error_msg,
        );
    }

    if result != PROVER_OK {
        return Err(anyhow::anyhow!(
            "Proof generation failed: {}",
            error_message(&error_msg)
        ));
    }

    Ok(ProofResult {
        proof: output_string("proof", &proof_buffer, proof_output_size)?,
        public_signals: output_string("public signals", &public_buffer, public_output_size)?,
    })
}

/// Wrapper for `groth16_prover_zkey_file`, which proves from a zkey file.
pub fn groth16_prover_zkey_file_wrapper(
    zkey_path: &str,
    wtns_buffer: Vec<u8>,
) -> Result<ProofResult> {
    let zkey_path_cstr = c_string("zkey path", zkey_path)?;
    let wtns = wtns_buffer.as_ptr() as *const c_void;
    let wtns_size = wtns_buffer.len() as c_ulonglong;

    let public_size = public_size_with(|size, error| unsafe {
        groth16_public_size_for_zkey_file(
            zkey_path_cstr.as_ptr(),
            size,
            error.as_mut_ptr() as *mut c_char,
            error.len() as c_ulonglong,
        )
    })?;
    check_public_size(public_size, std::fs::metadata(zkey_path)?.len())?;

    prove_with(
        public_size,
        |proof, proof_len, public, public_len, error| unsafe {
            groth16_prover_zkey_file(
                zkey_path_cstr.as_ptr(),
                wtns,
                wtns_size,
                proof.as_mut_ptr() as *mut c_char,
                proof_len,
                public.as_mut_ptr() as *mut c_char,
                public_len,
                error.as_mut_ptr() as *mut c_char,
                error.len() as c_ulonglong,
            )
        },
    )
}

/// Wrapper for `groth16_prover`, which proves from an in-memory zkey buffer.
pub fn groth16_prover_zkey_buffer_wrapper(
    zkey_buffer: &[u8],
    wtns_buffer: &[u8],
) -> Result<ProofResult> {
    let zkey = zkey_buffer.as_ptr() as *const c_void;
    let zkey_size = zkey_buffer.len() as c_ulonglong;
    let wtns = wtns_buffer.as_ptr() as *const c_void;
    let wtns_size = wtns_buffer.len() as c_ulonglong;

    let public_size = public_size_with(|size, error| unsafe {
        groth16_public_size_for_zkey_buf(
            zkey,
            zkey_size,
            size,
            error.as_mut_ptr() as *mut c_char,
            error.len() as c_ulonglong,
        )
    })?;
    check_public_size(public_size, zkey_size)?;

    prove_with(
        public_size,
        |proof, proof_len, public, public_len, error| unsafe {
            groth16_prover(
                zkey,
                zkey_size,
                wtns,
                wtns_size,
                proof.as_mut_ptr() as *mut c_char,
                proof_len,
                public.as_mut_ptr() as *mut c_char,
                public_len,
                error.as_mut_ptr() as *mut c_char,
                error.len() as c_ulonglong,
            )
        },
    )
}

/// Wrapper for `groth16_verify`.
///
/// Returns `Ok(true)` for a valid proof and `Ok(false)` for an invalid one, and an
/// error if rapidsnark can't check the proof, for instance because an input is
/// not valid JSON.
pub fn groth16_verify_wrapper(proof: &str, inputs: &str, verification_key: &str) -> Result<bool> {
    let proof = c_string("proof", proof)?;
    let inputs = c_string("inputs", inputs)?;
    let verification_key = c_string("verification key", verification_key)?;

    let mut error_msg = vec![0u8; ERROR_MSG_SIZE];
    let result = unsafe {
        groth16_verify(
            proof.as_ptr(),
            inputs.as_ptr(),
            verification_key.as_ptr(),
            error_msg.as_mut_ptr() as *mut c_char,
            error_msg.len() as c_ulong,
        )
    };
    match result {
        VERIFIER_VALID_PROOF => Ok(true),
        VERIFIER_INVALID_PROOF => Ok(false),
        _ => Err(anyhow::anyhow!(
            "Proof verification failed: {}",
            error_message(&error_msg)
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_message_stops_at_nul() {
        assert_eq!(error_message(b"bad zkey\0garbage"), "bad zkey");
        assert_eq!(error_message(b"no terminator"), "no terminator");
    }

    #[test]
    fn c_string_rejects_nul() {
        assert_eq!(c_string("proof", "{}").unwrap().as_bytes(), b"{}");
        let error = c_string("proof", "{\0}").unwrap_err().to_string();
        assert_eq!(error, "proof contains a NUL byte");
    }

    #[test]
    fn check_public_size_rejects_size_past_zkey() {
        assert!(check_public_size(168, 168).is_ok());
        let error = check_public_size(169, 168).unwrap_err().to_string();
        assert_eq!(
            error,
            "Invalid zkey: its public signals need 169 bytes, but the zkey has only 168"
        );
    }

    #[test]
    fn prove_with_retries_with_the_requested_sizes() {
        let mut calls = 0;
        let result = prove_with(4, |proof, proof_len, public, public_len, error| {
            calls += 1;
            if calls == 1 {
                assert_eq!(public.len(), 5);
                error[..5].copy_from_slice(b"short");
                *proof_len = 2000;
                *public_len = 1000;
                return PROVER_ERROR_SHORT_BUFFER;
            }
            assert_eq!((proof.len(), *proof_len), (2001, 2001));
            assert_eq!((public.len(), *public_len), (1001, 1001));
            assert!(error.iter().all(|byte| *byte == 0));
            proof[..2].copy_from_slice(b"{}");
            *proof_len = 2;
            public[..6].copy_from_slice(b"[\"33\"]");
            *public_len = 6;
            PROVER_OK
        })
        .unwrap();

        assert_eq!(calls, 2);
        assert_eq!(result.proof, "{}");
        assert_eq!(result.public_signals, "[\"33\"]");
    }

    #[test]
    fn prove_with_retries_only_once() {
        let mut calls = 0;
        let result = prove_with(4, |_, _, _, _, error| {
            calls += 1;
            error[..5].copy_from_slice(b"short");
            PROVER_ERROR_SHORT_BUFFER
        });

        assert_eq!(calls, 2);
        let error = result.err().unwrap().to_string();
        assert_eq!(error, "Proof generation failed: short");
    }

    #[test]
    fn buffer_len_with_null_rejects_overflow() {
        assert_eq!(buffer_len_with_null(4, "proof").unwrap(), 5);
        assert!(buffer_len_with_null(c_ulonglong::MAX, "proof").is_err());
    }

    #[test]
    fn output_string_rejects_size_past_buffer() {
        assert_eq!(output_string("proof", b"abc\0", 3).unwrap(), "abc");
        assert!(output_string("proof", b"abc", 4).is_err());
        assert!(output_string("proof", &[0xff, 0xfe], 2).is_err());
    }
}
