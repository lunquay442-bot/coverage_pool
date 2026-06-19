#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Symbol};

/// On-chain profile of a pool member: how much coverage they declared
/// and how much premium they have paid in so far.
#[derive(Clone)]
#[contracttype]
pub struct Member {
    /// Maximum claim amount the member is allowed to file (set on join).
    pub coverage_amount: u64,
    /// Cumulative premium contributed by this member.
    pub premium_paid: u64,
    /// Whether the member is currently in good standing in the pool.
    pub active: bool,
}

/// A filed claim with voting state. The `voters` map records which
/// assessors have already voted and what they voted, to prevent double voting.
#[derive(Clone)]
#[contracttype]
pub struct Claim {
    /// Address of the member who filed the claim.
    pub claimant: Address,
    /// Payout requested by the claimant.
    pub amount: u64,
    /// Short hash / symbol reference to the off-chain evidence document.
    pub evidence_hash: Symbol,
    /// Number of assessor approvals received so far.
    pub approvals: u32,
    /// Number of assessor rejections received so far.
    pub rejections: u32,
    /// Record of which assessors have voted and how (true = approve).
    pub voters: Map<Address, bool>,
    /// Whether the claim has already been paid out from the pool.
    pub executed: bool,
    /// Ledger timestamp at the moment the claim was filed.
    pub filed_at: u64,
}

/// Storage keys used by the contract. Using a tagged enum keeps all
/// keys namespaced and avoids stringly-typed collisions.
#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    /// Admin address that may register new claim assessors.
    Admin,
    /// Total premium currently held in the pool.
    PoolBalance,
    /// Next claim id to assign when a new claim is filed.
    NextClaimId,
    /// Per-member profile.
    Member(Address),
    /// Whether a given address is a registered claim assessor.
    Assessor(Address),
    /// A claim stored by its numeric id.
    Claim(u64),
}

/// A decentralized insurance coverage pool: members pay premiums into a
/// shared pool, file claims when something goes wrong, and a quorum of
/// registered assessors votes on whether each claim should be paid out
/// from the collected premiums.
#[contract]
pub struct CoveragePool;

#[contractimpl]
impl CoveragePool {
    /// Initialize the coverage pool with an admin who is allowed to
    /// register claim assessors. Must be called exactly once.
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::PoolBalance, &0u64);
        env.storage().instance().set(&DataKey::NextClaimId, &1u64);
    }

    /// Register a new claim assessor. Only the admin can call this.
    /// Assessors are the only addresses that may vote on claims.
    pub fn register_assessor(env: Env, assessor: Address) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        admin.require_auth();
        env.storage()
            .instance()
            .set(&DataKey::Assessor(assessor), &true);
    }

    /// Join the pool as a member with a declared `coverage_amount`,
    /// which sets the maximum payout that member can ever claim.
    /// The member must authorize the join transaction.
    pub fn join_pool(env: Env, member: Address, coverage_amount: u64) {
        member.require_auth();
        if coverage_amount == 0 {
            panic!("Coverage amount must be positive");
        }
        let member_data = Member {
            coverage_amount,
            premium_paid: 0,
            active: true,
        };
        env.storage()
            .instance()
            .set(&DataKey::Member(member), &member_data);
    }

    /// Deposit a premium of `amount` into the pool on behalf of `member`.
    /// The premium is added to the member's running total and to the
    /// shared pool balance that backs all claim payouts.
    /// Returns the new total pool balance after the deposit.
    pub fn deposit_premium(env: Env, member: Address, amount: u64) -> u64 {
        member.require_auth();
        if amount == 0 {
            panic!("Amount must be positive");
        }
        let key = DataKey::Member(member);
        let mut member_data: Member = env
            .storage()
            .instance()
            .get(&key)
            .expect("Member not found");
        if !member_data.active {
            panic!("Member is not active");
        }
        member_data.premium_paid += amount;
        env.storage().instance().set(&key, &member_data);

        let balance: u64 = env
            .storage()
            .instance()
            .get(&DataKey::PoolBalance)
            .unwrap_or(0);
        let new_balance = balance + amount;
        env.storage()
            .instance()
            .set(&DataKey::PoolBalance, &new_balance);
        new_balance
    }

    /// File a new claim against the pool. The caller must be an active
    /// member and the claim amount must not exceed their declared
    /// coverage. `evidence_hash` is a short `Symbol` referencing the
    /// off-chain evidence (IPFS hash, document id, etc.).
    /// Returns the numeric `claim_id` assigned to the new claim.
    pub fn file_claim(
        env: Env,
        member: Address,
        amount: u64,
        evidence_hash: Symbol,
    ) -> u64 {
        member.require_auth();
        if amount == 0 {
            panic!("Claim amount must be positive");
        }
        let key = DataKey::Member(member.clone());
        let member_data: Member = env
            .storage()
            .instance()
            .get(&key)
            .expect("Member not found");
        if !member_data.active {
            panic!("Member is not active");
        }
        if amount > member_data.coverage_amount {
            panic!("Claim exceeds coverage amount");
        }

        let claim_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextClaimId)
            .unwrap_or(1);
        let claim = Claim {
            claimant: member,
            amount,
            evidence_hash,
            approvals: 0,
            rejections: 0,
            voters: Map::new(&env),
            executed: false,
            filed_at: env.ledger().timestamp(),
        };
        env.storage()
            .instance()
            .set(&DataKey::Claim(claim_id), &claim);
        env.storage()
            .instance()
            .set(&DataKey::NextClaimId, &(claim_id + 1));
        claim_id
    }

    /// Cast an assessor vote on a filed claim. `approve = true` counts
    /// as an approval, `false` as a rejection. Each assessor may vote
    /// at most once per claim, and only registered assessors may vote.
    pub fn vote_claim(env: Env, assessor: Address, claim_id: u64, approve: bool) {
        assessor.require_auth();
        let is_assessor: bool = env
            .storage()
            .instance()
            .get(&DataKey::Assessor(assessor.clone()))
            .unwrap_or(false);
        if !is_assessor {
            panic!("Address is not a registered assessor");
        }
        let key = DataKey::Claim(claim_id);
        let mut claim: Claim = env
            .storage()
            .instance()
            .get(&key)
            .expect("Claim not found");
        if claim.executed {
            panic!("Claim already executed");
        }
        if claim.voters.get(assessor.clone()).is_some() {
            panic!("Assessor has already voted");
        }
        claim.voters.set(assessor.clone(), approve);
        if approve {
            claim.approvals += 1;
        } else {
            claim.rejections += 1;
        }
        env.storage().instance().set(&key, &claim);
    }

    /// Execute a claim once voting has produced more approvals than
    /// rejections. Deducts the claim amount from the pool balance and
    /// marks the claim as executed so it cannot be paid twice.
    /// Returns `true` on a successful payout.
    pub fn execute_claim(env: Env, claim_id: u64) -> bool {
        let key = DataKey::Claim(claim_id);
        let mut claim: Claim = env
            .storage()
            .instance()
            .get(&key)
            .expect("Claim not found");
        if claim.executed {
            panic!("Claim already executed");
        }
        if claim.approvals <= claim.rejections {
            panic!("Claim not approved by assessors");
        }
        let balance: u64 = env
            .storage()
            .instance()
            .get(&DataKey::PoolBalance)
            .unwrap_or(0);
        if claim.amount > balance {
            panic!("Insufficient pool balance");
        }
        let new_balance = balance - claim.amount;
        env.storage()
            .instance()
            .set(&DataKey::PoolBalance, &new_balance);
        claim.executed = true;
        env.storage().instance().set(&key, &claim);
        true
    }

    /// Return the current pool balance (sum of all premiums deposited
    /// minus all executed claim payouts).
    pub fn pool_balance(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::PoolBalance)
            .unwrap_or(0)
    }

    /// Look up a member's on-chain profile, or `None` if they have
    /// not joined the pool.
    pub fn get_member(env: Env, member: Address) -> Option<Member> {
        env.storage().instance().get(&DataKey::Member(member))
    }

    /// Look up a claim by its numeric id, or `None` if no such claim
    /// has been filed.
    pub fn get_claim(env: Env, claim_id: u64) -> Option<Claim> {
        env.storage().instance().get(&DataKey::Claim(claim_id))
    }
}
