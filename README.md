# coverage_pool

## Project Title
coverage_pool

## Project Description
Traditional insurance is slow, opaque, and centralized: premiums disappear into a single insurer, claims take weeks to be reviewed, and policyholders have to trust that the company will actually pay out. **coverage_pool** is a decentralized insurance coverage pool built on the Stellar network using Soroban smart contracts. Members pool their premiums together, file claims with cryptographic evidence when something goes wrong, and a registered quorum of assessors votes on whether each claim should be paid. Because the pool's logic and balance are enforced by a smart contract, anyone can verify how much money is in the pool, who voted, and which claims have been paid out.

## Project Vision
The long-term vision is to make community-driven risk coverage accessible to anyone with a Stellar wallet, with no insurance company in the middle. By moving premium collection, claim filing, voting, and payout into on-chain logic, coverage_pool aims to become a building block for niche mutual-insurance products — crop insurance for smallholder farmers, travel coverage for freelancers, equipment insurance for open-source hardware teams, and so on. Eventually, multiple coverage pools with different risk profiles, assessors, and claim rules can be deployed side by side and composed into broader DeFi risk markets.

## Key Features
- **Pool membership with declared coverage** — anyone can `join_pool` with a maximum coverage amount, and the contract records their on-chain profile.
- **Premium deposits that back the pool** — `deposit_premium` increases both the member's contribution tally and the shared pool balance that funds payouts.
- **Evidence-backed claim filing** — `file_claim` lets a member submit a claim up to their coverage limit, attaching a short `evidence_hash` symbol that points to off-chain proof (e.g. an IPFS CID or report id).
- **Assessor-based voting** — the admin registers assessors, and each registered assessor can cast a single `vote_claim` (approve / reject) per claim.
- **Trustless payout execution** — `execute_claim` only succeeds when approvals strictly outnumber rejections, deducts the payout from the pool balance, and marks the claim as executed to prevent double payment.
- **Transparent read-only views** — `pool_balance`, `get_member`, and `get_claim` let any client (wallet, frontend, or another contract) audit the current state of the pool.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** finance dApp — see `contracts/coverage_pool/src/lib.rs` for the full coverage_pool business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `<to be deployed on Stellar Testnet>`
- **Explorer template:** `https://stellar.expert/explorer/testnet/contract/<CONTRACT_ID>`
- **Screenshot of deployed contract on Stellar Expert:**
  `_(Screenshot of the contract page on Stellar Expert will appear here after deploy.)_`


## Future Scope
- **Real-asset premium settlement** — integrate with Stellar's native asset (XLM) or a stablecoin (e.g. USDC) so `deposit_premium` and `execute_claim` move actual on-chain value, not just internal accounting.
- **Weighted voting by stake** — let assessors' votes be weighted by their own premium contribution or by a reputation score, instead of one-assessor-one-vote.
- **Time-locked claim review** — add a voting window after `file_claim`; claims with no quorum by the deadline are auto-rejected or auto-escalated.
- **Slashing for false claims** — penalize claimants whose claims are rejected, either by burning premium credit or temporarily deactivating the member.
- **Multi-coverage product catalog** — deploy several pool instances with different coverage caps, assessor sets, and premium curves, and surface them through a shared registry contract.
- **Off-chain evidence standard** — define a canonical JSON schema for the document referenced by `evidence_hash`, so assessors and frontends can verify evidence consistently.
- **Frontend dApp** — a Freighter-connected web UI to join the pool, deposit premiums, file claims with evidence uploads, and watch live voting results in real time.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `coverage_pool` (finance)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
