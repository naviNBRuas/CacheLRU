# Contribution Guidelines

## 1. Overview
We welcome contributions to the `CacheLRU` research project. To maintain the academic integrity and structural robustness of the codebase, all contributors must adhere to the following strict guidelines.

## 2. Coding Standards

### 2.1 Type System
*   **Strict Typing:** Explicitly define types where ambiguity might arise. Avoid excessive use of `unwrap()` in production code paths; use `Result` or `Option` propagation.
*   **Safety:** `unsafe` blocks are strictly prohibited unless accompanied by a formal proof (comment block) explaining why the borrow checker must be circumvented and why the operation is sound.

### 2.2 Documentation
*   **Docstrings:** All public structs, enums, traits, and functions must possess Rustdoc (`///`) comments.
*   **Content:** Documentation must explain *why* an algorithm is used, its Big O complexity (Time and Space), and any invariants it maintains.
*   **Style:** Use the imperative mood (e.g., "Constructs a new instance" not "This function will construct...").

## 3. Testing Protocol
*   **Unit Tests:** Must cover the happy path, edge cases (empty, full, expired), and error conditions.
*   **Integration Tests:** Must simulate concurrent workloads to verify thread safety.
*   **Benchmarks:** Performance-critical changes must be accompanied by `criterion` benchmark results demonstrating the impact.

## 4. Submission Process
1.  Fork the repository.
2.  Create a feature branch following the convention `feat/academic-description`.
3.  Ensure `cargo fmt` and `cargo clippy -- -D warnings` pass.
4.  Submit a Pull Request with a description mapping your changes to the project's architectural goals.

## 5. Governance
This project follows a Benevolent Dictator For Life (BDFL) model. Major architectural decisions are made by the lead maintainer after community consultation.