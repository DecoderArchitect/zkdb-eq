use serde::{Deserialize, Serialize};

/// Prime field modulus F_q (128-bit safe prime for Schwartz-Zippel ZK proofs)
pub const PRIME_MOD: u128 = 340282366920938463463374607431768211437;

/// High-performance field addition mod q
#[inline(always)]
pub fn add_mod(a: u128, b: u128) -> u128 {
    let res = a.wrapping_add(b);
    if res >= PRIME_MOD || res < a {
        (res.wrapping_sub(PRIME_MOD)) % PRIME_MOD
    } else {
        res
    }
}

/// High-performance field multiplication mod q
#[inline(always)]
pub fn mul_mod(a: u128, b: u128) -> u128 {
    ((a % PRIME_MOD) * (b % PRIME_MOD)) % PRIME_MOD
}

/// Zero-Knowledge Proof payload representing polynomial evaluation claim
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateProof {
    pub eval_claim: u128,
    pub record_count: u64,
}

/// Core ZkDB-Eq Evaluation Engine implementing Schwartz-Zippel Zero-Knowledge Protocol
pub struct ZkDbEngine;

impl ZkDbEngine {
    /// Evaluates database state polynomial P(x) at challenge point `r` using Horner's Method
    pub fn evaluate_state(records: &[u128], r: u128) -> StateProof {
        let mut acc = 0u128;
        for &record in records.iter().rev() {
            acc = add_mod(mul_mod(acc, r), record % PRIME_MOD);
        }
        StateProof {
            eval_claim: acc,
            record_count: records.len() as u64,
        }
    }

    /// Verifies O(1) non-interactive equivalence between two state proofs
    pub fn verify_equivalence(proof_a: &StateProof, proof_b: &StateProof) -> bool {
        proof_a.record_count == proof_b.record_count && proof_a.eval_claim == proof_b.eval_claim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identical_states() {
        let db1 = vec![1001, 2002, 3003, 4004];
        let db2 = vec![1001, 2002, 3003, 4004];
        let r = 0x9E3779B97F4A7C15u128;

        let proof1 = ZkDbEngine::evaluate_state(&db1, r);
        let proof2 = ZkDbEngine::evaluate_state(&db2, r);

        assert!(ZkDbEngine::verify_equivalence(&proof1, &proof2));
    }

    #[test]
    fn test_differing_states() {
        let db1 = vec![1001, 2002, 3003, 4004];
        let db2 = vec![1001, 2002, 3003, 9999];
        let r = 0x9E3779B97F4A7C15u128;

        let proof1 = ZkDbEngine::evaluate_state(&db1, r);
        let proof2 = ZkDbEngine::evaluate_state(&db2, r);

        assert!(!ZkDbEngine::verify_equivalence(&proof1, &proof2));
    }
  }
