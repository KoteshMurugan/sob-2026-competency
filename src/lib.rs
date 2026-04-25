//! Summer of Bitcoin 2026 — Smite competency test, Test 3.
//!
//! Build a simple Bitcoin transaction with one input and one output using the
//! `bitcoin` crate.

use std::str::FromStr;

use bitcoin::{
    absolute::LockTime,
    transaction::Version,
    Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Txid, Witness,
};

/// Construct an unsigned Bitcoin transaction with a single input and a single output.
///
/// The returned transaction is valid in *structure* (it deserializes, has the right
/// version, locktime, input count, and output count) but is **unsigned** — the
/// caller is responsible for producing a witness or `script_sig` for the input
/// before broadcast. RBF is enabled via the input's sequence number.
///
/// # Arguments
///
/// * `prev_txid_hex`  — hex-encoded txid of the UTXO being spent.
/// * `prev_vout`      — output index of that UTXO.
/// * `dest_script`    — `scriptPubKey` of the destination output.
/// * `value_sats`     — amount sent to the destination, in satoshis.
pub fn build_simple_tx(
    prev_txid_hex: &str,
    prev_vout: u32,
    dest_script: ScriptBuf,
    value_sats: u64,
) -> Result<Transaction, Box<dyn std::error::Error>> {
    let prev_txid = Txid::from_str(prev_txid_hex)?;

    let input = TxIn {
        previous_output: OutPoint::new(prev_txid, prev_vout),
        script_sig: ScriptBuf::new(),
        sequence: Sequence::ENABLE_RBF_NO_LOCKTIME,
        witness: Witness::new(),
    };

    let output = TxOut {
        value: Amount::from_sat(value_sats),
        script_pubkey: dest_script,
    };

    Ok(Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![input],
        output: vec![output],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::{Address, Network};

    const PREV_TXID: &str =
        "5e3ab20e1d6c7c0e1d8b3c8d6f5a4b3c2d1e0f9a8b7c6d5e4f3a2b1c0d9e8f7a";

    fn signet_p2wpkh() -> ScriptBuf {
        Address::from_str("tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx")
            .unwrap()
            .require_network(Network::Signet)
            .unwrap()
            .script_pubkey()
    }

    #[test]
    fn builds_a_valid_one_in_one_out_tx() {
        let tx = build_simple_tx(PREV_TXID, 0, signet_p2wpkh(), 50_000)
            .expect("transaction should build");

        assert_eq!(tx.version, Version::TWO);
        assert_eq!(tx.lock_time, LockTime::ZERO);
        assert_eq!(tx.input.len(), 1);
        assert_eq!(tx.output.len(), 1);
        assert_eq!(tx.input[0].previous_output.vout, 0);
        assert_eq!(tx.input[0].sequence, Sequence::ENABLE_RBF_NO_LOCKTIME);
        assert_eq!(tx.output[0].value, Amount::from_sat(50_000));
        assert!(tx.output[0].script_pubkey.is_p2wpkh());
    }

    #[test]
    fn rejects_invalid_txid() {
        let err = build_simple_tx("not-a-txid", 0, signet_p2wpkh(), 50_000);
        assert!(err.is_err());
    }
}
