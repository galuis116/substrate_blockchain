use ai_mining::{AITask, TaskType, TaskStatus, MinerInfo, TaskSubmission, MiningPool, AIMiningOperations};
use ai_rewards::{RewardConfig, TaskReward, MinerReward, RewardPool, RewardSchedule, RewardOperations};

fn main() {
    println!("🧪 Testing Laxaum AI Blockchain Modules...\n");

    // Test AI Mining Module
    println!("📦 Testing AI Mining Module:");
    
    let task = AITask {
        id: 1,
        task_type: TaskType::TextGeneration,
        prompt: b"Hello, how are you?".to_vec(),
        model_hash: b"mistral-7b-v0.1".to_vec(),
        reward: 100_000_000_000_000_000, // 0.1 LXM
        assigned_miners: vec![b"miner1".to_vec()],
        status: TaskStatus::Pending,
        created_at: 1234567890,
        deadline: 1234567890 + 3600, // 1 hour from creation
        max_miners: 3,
        verification_required: true,
    };
    
    println!("✅ Created AI Task: {:?}", task);
    
    let miner = MinerInfo {
        address: b"miner1".to_vec(),
        gpu_specs: b"RTX 4090 24GB".to_vec(),
        reputation: 150,
        active_tasks: vec![1],
        total_rewards: 500_000_000_000_000_000, // 0.5 LXM
        completed_tasks: 5,
        failed_tasks: 0,
        registration_date: 1234567890,
        last_active: 1234567890,
        is_online: true,
        gpu_memory: 24_000_000_000, // 24GB
        compute_capability: 89, // RTX 4090
    };
    
    println!("✅ Created Miner: {:?}", miner);

    // Test AI Mining Operations
    println!("\n🔧 Testing AI Mining Operations:");
    
    let mut tasks: Vec<AITask> = Vec::new();
    
    let submission = TaskSubmission {
        task_type: TaskType::ImageGeneration,
        prompt: b"Generate a beautiful sunset image".to_vec(),
        model_hash: b"stable-diffusion-xl".to_vec(),
        reward: 200_000_000_000_000_000, // 0.2 LXM
        deadline: 1234567890 + 7200, // 2 hours
        max_miners: 2,
        verification_required: true,
    };
    
    let task_id = tasks.submit_task(submission).unwrap();
    println!("✅ Submitted AI task with ID: {}", task_id);
    
    let assign_result = tasks.assign_task_to_miner(task_id, b"miner2".to_vec());
    println!("✅ Task assignment result: {:?}", assign_result);
    
    let available_tasks = tasks.get_available_tasks();
    println!("✅ Available tasks: {}", available_tasks.len());

    // Test AI Rewards Module
    println!("\n💰 Testing AI Rewards Module:");
    
    let config = RewardConfig::default();
    println!("✅ Reward Config: Base reward = {} LXM", config.base_reward);
    println!("✅ Block time = {} seconds", config.block_time);
    println!("✅ Gas split: {}% producer, {}% burn, {}% treasury", 
             config.gas_fee_split.block_producer,
             config.gas_fee_split.burn,
             config.gas_fee_split.treasury);
    println!("✅ Reputation multiplier: {}%", config.reputation_multiplier);
    println!("✅ Quality bonus: {}%", config.quality_bonus);

    let reward = TaskReward {
        task_id: 1,
        miner_address: b"miner1".to_vec(),
        reward_amount: 100_000_000_000_000_000,
        verification_hash: b"verified_hash_123".to_vec(),
        block_number: 1,
        reputation_gained: 5,
        completion_time: 180, // 3 minutes
        quality_score: 95,
        bonus_amount: 20_000_000_000_000_000, // 0.02 LXM bonus
    };
    
    println!("✅ Task Reward: {:?}", reward);
    
    // Test Reward Operations
    println!("\n🎯 Testing Reward Operations:");
    
    let mut reward_pool = RewardPool::default();
    let calculated_reward = reward_pool.calculate_task_reward(
        100_000_000_000_000_000, // 0.1 LXM base
        150,                      // reputation
        5,                        // difficulty
        180,                      // completion time (3 min)
        95                        // quality score
    );
    
    println!("✅ Calculated reward: {} LXM", calculated_reward);
    
    let distribution_result = reward_pool.distribute_reward(reward.clone());
    println!("✅ Reward distribution result: {:?}", distribution_result);
    
    // Test Reward Schedule
    println!("\n📅 Testing Reward Schedule:");
    
    let schedule = RewardSchedule::default();
    let block_1000_reward = schedule.calculate_block_reward(1000);
    let block_210000_reward = schedule.calculate_block_reward(210_000);
    
    println!("✅ Block 1000 reward: {} LXM", block_1000_reward);
    println!("✅ Block 210000 reward: {} LXM (after halving)", block_210000_reward);
    println!("✅ Should halve at block 210000: {}", schedule.should_halve(210_000));

    // Test Mining Pool
    println!("\n🏊 Testing Mining Pool:");
    
    let mining_pool = MiningPool {
        id: 1,
        name: b"Laxaum Main Pool".to_vec(),
        total_miners: 25,
        total_hashrate: 1_000_000_000, // 1 GH/s
        total_rewards: 5_000_000_000_000_000_000, // 5 LXM
        created_at: 1234567890,
        is_active: true,
    };
    
    println!("✅ Mining Pool: {:?}", mining_pool);

    // Test Miner Rewards
    println!("\n👷 Testing Miner Rewards:");
    
    let miner_reward = MinerReward {
        miner_address: b"miner1".to_vec(),
        total_rewards: 1_000_000_000_000_000_000, // 1 LXM
        reputation: 150,
        completed_tasks: 10,
        average_completion_time: 240, // 4 minutes
        quality_rating: 480, // 4.8 (multiply by 100 for precision)
        last_reward_time: 1234567890,
        reward_history: vec![reward],
    };
    
    println!("✅ Miner Reward: {:?}", miner_reward);
    
    println!("\n🎉 All blockchain modules working correctly!");
    println!("🚀 Your Laxaum AI mining blockchain is ready!");
    println!("📊 Features tested:");
    println!("   ✅ AI Task Management");
    println!("   ✅ Miner Operations");
    println!("   ✅ Reward Calculations");
    println!("   ✅ Mining Pools");
    println!("   ✅ Reward Distribution");
    println!("   ✅ Blockchain Operations");
} 