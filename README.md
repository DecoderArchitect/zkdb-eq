# ZkDB-Eq: Zero-Knowledge Database Equivalence Engine

ZkDB-Eq is a high-performance, asynchronous Zero-Knowledge (ZK) state verification engine implemented in zero-allocation Rust. It enables $O(1)$ non-interactive verification for proving identity between massive database states without revealing underlying data records or relying on heavy cryptographic hash trees.

## Mathematical Foundation

ZkDB-Eq leverages the **Schwartz-Zippel Lemma** over finite fields $\mathbb{F}_q$. Given two database instances mapped to multivariate polynomials $P_A(x_1, \dots, x_n)$ and $P_B(x_1, \dots, x_n)$ over $\mathbb{F}_q$:

$$\mathbb{P}_{r \leftarrow \mathbb{F}_q}[P_A(r) = P_B(r) \mid P_A \neq P_B] \leq \frac{d}{\vert{}\mathbb{F}_q\vert{}}$$

Where $d$ represents maximum polynomial degree. By evaluating polynomials at uniformly sampled random field points $r \in \mathbb{F}_q$, ZkDB-Eq transforms $O(N)$ row-by-row data comparisons into sub-millisecond field arithmetic operations.

## Key Features

* **Zero-Allocation Async Pipeline:** Built on Tokio stream buffers for optimized disk I/O throughput.
* **$O(1)$ Non-Interactive Verification:** Sub-second proof generation with sound error probability ($\leq 2^{-128}$).
* **Horner's Method Polynomial Evaluation:** Fast finite field evaluation minimizing scalar multiplications.
* **Strict Privacy Guarantees:** No plain data leak; verification occurs entirely within field evaluations.

## Project Structure

```text
zkdb-eq/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   └── main.rs
└── application.md
