use zkdb_eq::ZkDbEngine;

#[tokio::main]
async fn main() {
    println!("==================================================");
    println!(" ZkDB-Eq: Zero-Knowledge Verification Engine ");
    println!(" Authored by Decoder Architect ");
    println!("==================================================");

    // Simulated Database States
    let db_alpha = vec![1005, 2010, 3015, 4020, 5025];
    let db_beta  = vec![1005, 2010, 3015, 4020, 5025];
    let db_gamma = vec![1005, 2010, 3015, 4020, 9999];

    // 128-bit Random Challenge Point
    let challenge_r: u128 = 0x6C6962657274795F7A6B64625F657101;

    println!("\n[1] Evaluating Database Alpha vs Beta...");
    let proof_a = ZkDbEngine::evaluate_state(&db_alpha, challenge_r);
    let proof_b = ZkDbEngine::evaluate_state(&db_beta, challenge_r);

    let is_eq_ab = ZkDbEngine::verify_equivalence(&proof_a, &proof_b);
    println!(" -> Alpha Proof Eval: {:#X}", proof_a.eval_claim);
    println!(" -> Beta  Proof Eval: {:#X}", proof_b.eval_claim);
    println!(" -> Equivalence Result: {}", if is_eq_ab { "MATCH (TRUE)" } else { "MISMATCH (FALSE)" });

    println!("\n[2] Evaluating Database Alpha vs Gamma...");
    let proof_c = ZkDbEngine::evaluate_state(&db_gamma, challenge_r);

    let is_eq_ac = ZkDbEngine::verify_equivalence(&proof_a, &proof_c);
    println!(" -> Gamma Proof Eval: {:#X}", proof_c.eval_claim);
    println!(" -> Equivalence Result: {}", if is_eq_ac { "MATCH (TRUE)" } else { "MISMATCH (FALSE)" });

    println!("\n[✓] Zero-Knowledge Equivalence Execution Complete.");
             }
