#![cfg_attr(not(feature = "std"), no_std)]

use codec::{Decode, Encode};
use scale_info::TypeInfo;
use serde::{Serialize, Deserialize};

// Simple Zero trait implementation
pub trait Zero {
    fn zero() -> Self;
}

impl Zero for u128 {
    fn zero() -> Self {
        0
    }
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct RewardConfig {
    pub base_reward: u128,           // 0.1 LXM per task
    pub block_time: u64,             // 6 seconds target
    pub gas_fee_split: GasFeeSplit,
    pub mining_treasury_split: u8,   // 0.1% of mining rewards
    pub reputation_multiplier: u32,  // Reputation bonus multiplier
    pub difficulty_bonus: u32,       // Difficulty-based bonus
    pub early_completion_bonus: u32, // Bonus for completing tasks early
    pub quality_bonus: u32,          // Bonus for high-quality results
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct GasFeeSplit {
    pub block_producer: u8,    // 70%
    pub burn: u8,              // 20%
    pub treasury: u8,          // 10%
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct TaskReward {
    pub task_id: u64,
    pub miner_address: Vec<u8>,
    pub reward_amount: u128,
    pub verification_hash: Vec<u8>,
    pub block_number: u64,
    pub reputation_gained: u32,
    pub completion_time: u64,
    pub quality_score: u32,
    pub bonus_amount: u128,
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct MinerReward {
    pub miner_address: Vec<u8>,
    pub total_rewards: u128,
    pub reputation: u32,
    pub completed_tasks: u64,
    pub average_completion_time: u64,
    pub quality_rating: u32, // Changed from f32 to u32 (multiply by 100 for precision)
    pub last_reward_time: u64,
    pub reward_history: Vec<TaskReward>,
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct RewardPool {
    pub total_distributed: u128,
    pub total_burned: u128,
    pub treasury_balance: u128,
    pub miner_pool: u128,
    pub validator_pool: u128,
    pub last_distribution: u64,
    pub distribution_interval: u64,
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct StakingReward {
    pub staker_address: Vec<u8>,
    pub staked_amount: u128,
    pub reward_amount: u128,
    pub staking_period: u64,
    pub apy: u32, // Changed from f32 to u32 (multiply by 100 for precision)
    pub last_claim: u64,
}

impl Default for RewardConfig {
    fn default() -> Self {
        Self {
            base_reward: 100_000_000_000_000_000, // 0.1 LXM (18 decimals)
            block_time: 6,
            gas_fee_split: GasFeeSplit {
                block_producer: 70,
                burn: 20,
                treasury: 10,
            },
            mining_treasury_split: 1, // 0.1%
            reputation_multiplier: 10, // 10% bonus per reputation point
            difficulty_bonus: 5,       // 5% bonus per difficulty level
            early_completion_bonus: 15, // 15% bonus for early completion
            quality_bonus: 20,         // 20% bonus for high quality
        }
    }
}

impl Default for MinerReward {
    fn default() -> Self {
        Self {
            miner_address: Vec::new(),
            total_rewards: Zero::zero(),
            reputation: 100,
            completed_tasks: 0,
            average_completion_time: 0,
            quality_rating: 0, // 0 = 0.0, 100 = 1.0, 480 = 4.8
            last_reward_time: 0,
            reward_history: Vec::new(),
        }
    }
}

impl Default for RewardPool {
    fn default() -> Self {
        Self {
            total_distributed: Zero::zero(),
            total_burned: Zero::zero(),
            treasury_balance: Zero::zero(),
            miner_pool: Zero::zero(),
            validator_pool: Zero::zero(),
            last_distribution: 0,
            distribution_interval: 86400, // 24 hours
        }
    }
}

// Reward calculation and distribution
pub trait RewardOperations {
    fn calculate_task_reward(&self, base_reward: u128, reputation: u32, difficulty: u64, completion_time: u64, quality_score: u32) -> u128;
    fn distribute_reward(&mut self, task_reward: TaskReward) -> Result<(), String>;
    fn update_miner_reputation(&mut self, miner_address: &[u8], reputation_change: i32) -> Result<(), String>;
    fn process_staking_rewards(&mut self, staking_period: u64) -> Vec<StakingReward>;
    fn burn_tokens(&mut self, amount: u128) -> Result<(), String>;
    fn add_to_treasury(&mut self, amount: u128) -> Result<(), String>;
}

impl RewardOperations for RewardPool {
    fn calculate_task_reward(&self, base_reward: u128, reputation: u32, difficulty: u64, completion_time: u64, quality_score: u32) -> u128 {
        let mut reward = base_reward;
        
        // Reputation bonus
        let reputation_bonus = (reputation as u128 * 10) / 100;
        reward += reputation_bonus;
        
        // Difficulty bonus
        let difficulty_bonus = (difficulty as u128 * 5) / 100;
        reward += difficulty_bonus;
        
        // Quality bonus
        let quality_bonus = (quality_score as u128 * 20) / 100;
        reward += quality_bonus;
        
        // Early completion bonus (simplified)
        if completion_time < 300 { // 5 minutes
            let early_bonus = (reward * 15) / 100;
            reward += early_bonus;
        }
        
        reward
    }
    
    fn distribute_reward(&mut self, task_reward: TaskReward) -> Result<(), String> {
        self.total_distributed += task_reward.reward_amount;
        self.miner_pool += task_reward.reward_amount;
        Ok(())
    }
    
    fn update_miner_reputation(&mut self, _miner_address: &[u8], _reputation_change: i32) -> Result<(), String> {
        // This would typically update miner reputation in a separate registry
        Ok(())
    }
    
    fn process_staking_rewards(&mut self, staking_period: u64) -> Vec<StakingReward> {
        // Calculate staking rewards based on period
        let _apy = match staking_period {
            0..=30 => 5,    // 5% APY for < 30 days
            31..=90 => 8,   // 8% APY for 30-90 days
            91..=365 => 12, // 12% APY for 90-365 days
            _ => 15,        // 15% APY for > 1 year
        };
        
        // This would typically calculate rewards for all stakers
        Vec::new()
    }
    
    fn burn_tokens(&mut self, amount: u128) -> Result<(), String> {
        self.total_burned += amount;
        Ok(())
    }
    
    fn add_to_treasury(&mut self, amount: u128) -> Result<(), String> {
        self.treasury_balance += amount;
        Ok(())
    }
}

// Reward distribution schedule
#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct RewardSchedule {
    pub block_rewards: u128,
    pub epoch_rewards: u128,
    pub annual_rewards: u128,
    pub inflation_rate: u32, // Changed from f32 to u32 (multiply by 100 for precision)
    pub halving_blocks: u64,
    pub last_halving: u64,
}

impl Default for RewardSchedule {
    fn default() -> Self {
        Self {
            block_rewards: 100_000_000_000_000_000, // 0.1 LXM per block
            epoch_rewards: 1_000_000_000_000_000_000, // 1 LXM per epoch
            annual_rewards: 10_000_000_000_000_000_000, // 10 LXM per year
            inflation_rate: 5, // 5% annual inflation (500 = 5.00%)
            halving_blocks: 210_000, // Halve every 210k blocks
            last_halving: 0,
        }
    }
}

impl RewardSchedule {
    pub fn calculate_block_reward(&self, block_number: u64) -> u128 {
        let halvings = block_number / self.halving_blocks;
        self.block_rewards / (2_u128.pow(halvings as u32))
    }
    
    pub fn should_halve(&self, block_number: u64) -> bool {
        block_number > 0 && block_number % self.halving_blocks == 0
    }
} 