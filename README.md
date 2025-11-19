# Grade Checker

## Project Description
The Grade Checker contract enables students and educators to store and retrieve grades on the Stellar blockchain. It allows associating student identifiers with grade information, creating an immutable record of academic performance. This provides a transparent way to track grades that cannot be altered once recorded. The contract uses minimal storage to keep costs low.

This contract is perfect for educational institutions, students, or educators who need to maintain verifiable grade records. By storing grades on the blockchain, you create a tamper-proof system where academic performance cannot be altered or disputed. Students can verify their grades, and institutions can demonstrate transparency in their grading processes. This makes it ideal for schools, universities, online learning platforms, or any educational institution that wants to provide verifiable academic records.

**Key Benefits:**
- **Immutable Records**: Grades are permanently stored and cannot be altered
- **Transparency**: Students can verify their grades on the blockchain
- **Academic Integrity**: Prevents grade tampering or manipulation
- **Verifiable Credentials**: Grades can be verified by third parties
- **Cost-Effective**: Low-cost solution for grade management
- **Long-Term Preservation**: Grades are preserved permanently

![Contract Explorer](img/contract-explorer.png)

**Contract Address:** `CATKA6DQYA7AUYD55QWSDHDPTHR3O4QH234R3WSLNDRVDRAZNL7KQK77`

**View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CATKA6DQYA7AUYD55QWSDHDPTHR3O4QH234R3WSLNDRVDRAZNL7KQK77](https://stellar.expert/explorer/testnet/contract/CATKA6DQYA7AUYD55QWSDHDPTHR3O4QH234R3WSLNDRVDRAZNL7KQK77)

## Features
- Simple getter function to check grades
- Simple setter function to set grades
- Basic storage model using student ID to grade mapping
- Minimal, gas-efficient logic

## Building the Contract

To build use:
```bash
stellar contract build
```

## Deploy to Testnet
Run:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/project-25.wasm \
  --source-account alice \
  --network testnet \
  --alias project-25
```

