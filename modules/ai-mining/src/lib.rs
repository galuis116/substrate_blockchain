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
pub struct AITask {
    pub id: u64,
    pub task_type: TaskType,
    pub prompt: Vec<u8>,
    pub model_hash: Vec<u8>,
    pub reward: u128,
    pub assigned_miners: Vec<Vec<u8>>,
    pub status: TaskStatus,
    pub created_at: u64,
    pub deadline: u64,
    pub max_miners: u32,
    pub verification_required: bool,
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub enum TaskType {
    TextGeneration,
    ImageGeneration,
    FineTuning,
    CodeGeneration,
    DataAnalysis,
    ModelTraining,
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Cancelled,
    Expired,
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct MinerInfo {
    pub address: Vec<u8>,
    pub gpu_specs: Vec<u8>,
    pub reputation: u32,
    pub active_tasks: Vec<u64>,
    pub total_rewards: u128,
    pub completed_tasks: u64,
    pub failed_tasks: u64,
    pub registration_date: u64,
    pub last_active: u64,
    pub is_online: bool,
    pub gpu_memory: u64,
    pub compute_capability: u32,
}

impl Default for MinerInfo {
    fn default() -> Self {
        Self {
            address: Vec::new(),
            gpu_specs: Vec::new(),
            reputation: 100,
            active_tasks: Vec::new(),
            total_rewards: Zero::zero(),
            completed_tasks: 0,
            failed_tasks: 0,
            registration_date: 0,
            last_active: 0,
            is_online: false,
            gpu_memory: 0,
            compute_capability: 0,
        }
    }
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct TaskSubmission {
    pub task_type: TaskType,
    pub prompt: Vec<u8>,
    pub model_hash: Vec<u8>,
    pub reward: u128,
    pub deadline: u64,
    pub max_miners: u32,
    pub verification_required: bool,
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct TaskResult {
    pub task_id: u64,
    pub miner_address: Vec<u8>,
    pub result_data: Vec<u8>,
    pub execution_time: u64,
    pub gpu_utilization: u32,
    pub memory_used: u64,
    pub verification_hash: Vec<u8>,
    pub submitted_at: u64,
}

#[derive(Encode, Decode, Clone, PartialEq, Eq, Debug, TypeInfo, Serialize, Deserialize)]
pub struct MiningPool {
    pub id: u64,
    pub name: Vec<u8>,
    pub total_miners: u32,
    pub total_hashrate: u64,
    pub total_rewards: u128,
    pub created_at: u64,
    pub is_active: bool,
}

impl Default for MiningPool {
    fn default() -> Self {
        Self {
            id: 0,
            name: Vec::new(),
            total_miners: 0,
            total_hashrate: 0,
            total_rewards: Zero::zero(),
            created_at: 0,
            is_active: false,
        }
    }
}

// AI Mining operations
pub trait AIMiningOperations {
    fn submit_task(&mut self, submission: TaskSubmission) -> Result<u64, String>;
    fn assign_task_to_miner(&mut self, task_id: u64, miner_address: Vec<u8>) -> Result<(), String>;
    fn complete_task(&mut self, result: TaskResult) -> Result<(), String>;
    fn update_miner_status(&mut self, miner_address: Vec<u8>, is_online: bool) -> Result<(), String>;
    fn get_available_tasks(&self) -> Vec<AITask>;
    fn get_miner_tasks(&self, miner_address: &[u8]) -> Vec<AITask>;
}

impl AIMiningOperations for Vec<AITask> {
    fn submit_task(&mut self, submission: TaskSubmission) -> Result<u64, String> {
        let task_id = self.len() as u64 + 1;
        let task = AITask {
            id: task_id,
            task_type: submission.task_type,
            prompt: submission.prompt,
            model_hash: submission.model_hash,
            reward: submission.reward,
            assigned_miners: Vec::new(),
            status: TaskStatus::Pending,
            created_at: chrono::Utc::now().timestamp() as u64,
            deadline: submission.deadline,
            max_miners: submission.max_miners,
            verification_required: submission.verification_required,
        };
        
        self.push(task);
        Ok(task_id)
    }
    
    fn assign_task_to_miner(&mut self, task_id: u64, miner_address: Vec<u8>) -> Result<(), String> {
        if let Some(task) = self.iter_mut().find(|t| t.id == task_id) {
            if task.status == TaskStatus::Pending && task.assigned_miners.len() < task.max_miners as usize {
                task.assigned_miners.push(miner_address);
                if !task.assigned_miners.is_empty() {
                    task.status = TaskStatus::InProgress;
                }
                Ok(())
            } else {
                Err("Task cannot be assigned".to_string())
            }
        } else {
            Err("Task not found".to_string())
        }
    }
    
    fn complete_task(&mut self, result: TaskResult) -> Result<(), String> {
        if let Some(task) = self.iter_mut().find(|t| t.id == result.task_id) {
            if task.assigned_miners.contains(&result.miner_address) {
                task.status = TaskStatus::Completed;
                Ok(())
            } else {
                Err("Miner not assigned to this task".to_string())
            }
        } else {
            Err("Task not found".to_string())
        }
    }
    
    fn update_miner_status(&mut self, _miner_address: Vec<u8>, _is_online: bool) -> Result<(), String> {
        // This would typically update miner status in a separate miner registry
        Ok(())
    }
    
    fn get_available_tasks(&self) -> Vec<AITask> {
        self.iter()
            .filter(|t| t.status == TaskStatus::Pending)
            .cloned()
            .collect()
    }
    
    fn get_miner_tasks(&self, miner_address: &[u8]) -> Vec<AITask> {
        self.iter()
            .filter(|t| t.assigned_miners.iter().any(|addr| addr == miner_address))
            .cloned()
            .collect()
    }
} 