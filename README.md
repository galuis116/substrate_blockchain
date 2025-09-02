# 🚀 Laxaum Node - Decentralized AI Mining Blockchain

A comprehensive Rust-based blockchain implementation for decentralized AI mining and computation, featuring real-time block production, AI task management, and sophisticated reward systems.

## 🌟 Features

### **Blockchain Core**
- **Real-time block production** with 6-second block times
- **Genesis block** and chain validation
- **Transaction processing** with multiple transaction types
- **Account management** with automatic account creation
- **Network statistics** and monitoring

### **AI Mining System**
- **Multi-type AI tasks**: Text generation, image generation, fine-tuning, code generation, data analysis, model training
- **Miner management** with reputation systems and GPU specifications
- **Task assignment** and completion tracking
- **Verification requirements** and quality scoring
- **Mining pools** for collaborative mining

### **Reward System**
- **Dynamic reward calculation** based on reputation, difficulty, and quality
- **Bonus systems** for early completion and high-quality results
- **Token burning** and treasury allocation
- **Staking rewards** with variable APY based on lock period
- **Halving schedule** for sustainable tokenomics

### **API & Integration**
- **RESTful HTTP API** with comprehensive endpoints
- **WebSocket support** for real-time communication
- **Polkadot.js compatibility** for blockchain explorer integration
- **CORS enabled** for web application integration

## 🏗️ Architecture

```
Laxaum Node
├── Blockchain Core
│   ├── Block Production
│   ├── Transaction Processing
│   ├── State Management
│   └── Network Statistics
├── AI Mining Module
│   ├── Task Management
│   ├── Miner Registry
│   ├── Assignment Logic
│   └── Quality Control
├── Rewards Module
│   ├── Reward Calculation
│   ├── Distribution Logic
│   ├── Staking System
│   └── Token Economics
└── API Layer
    ├── HTTP Endpoints
    ├── WebSocket Support
    └── RPC Compatibility
```

## 🚀 Quick Start

### **Prerequisites**
- Rust 1.70+ and Cargo
- Windows, macOS, or Linux

### **Installation**
```bash
# Clone the repository
git clone <repository-url>
cd blockchain

# Build the project
cargo build --release

# Run the main blockchain node
cargo run --bin laxaum-node

# Test the modules
cargo run --bin test_modules
```

### **Running the Node**
```bash
cargo run --bin laxaum-node
```

The node will start on `http://localhost:9944` with the following features:
- **Block production** every 6 seconds
- **HTTP API** for blockchain interactions
- **WebSocket** for real-time updates
- **Automatic mining rewards** distribution

## 📡 API Endpoints

### **System Information**
| Endpoint | Method | Description |
|----------|--------|-------------|
| `/system/name` | GET | Blockchain node name |
| `/system/version` | GET | Software version |
| `/system/chain` | GET | Chain identifier |

### **Blockchain Data**
| Endpoint | Method | Description |
|----------|--------|-------------|
| `/blocks/{number}` | GET | Get specific block |
| `/blocks/latest` | GET | Get latest block |
| `/transactions` | POST | Submit transaction |
| `/transactions/{hash}` | GET | Get transaction details |

### **AI Mining Operations**
| Endpoint | Method | Description |
|----------|--------|-------------|
| `/mining/tasks` | GET | List all AI tasks |
| `/mining/tasks/{id}` | GET | Get specific task |
| `/mining/tasks` | POST | Submit new AI task |
| `/mining/miners` | GET | List all miners |
| `/mining/miners/{address}` | GET | Get miner details |
| `/mining/miners` | POST | Register new miner |

### **Account & Network**
| Endpoint | Method | Description |
|----------|--------|-------------|
| `/accounts/{address}` | GET | Get account information |
| `/network/stats` | GET | Network statistics |

### **WebSocket**
| Endpoint | Protocol | Description |
|----------|----------|-------------|
| `/ws` | WebSocket | Real-time blockchain updates |

## 💰 Tokenomics

### **LXM Token**
- **Total Supply**: 1,000,000 LXM
- **Initial Distribution**: 1,000 LXM per account
- **Block Reward**: 0.1 LXM per block
- **Halving**: Every 210,000 blocks

### **Reward Structure**
- **Base Reward**: 0.1 LXM per task
- **Reputation Bonus**: Up to 10% based on miner reputation
- **Difficulty Bonus**: Up to 5% based on task difficulty
- **Quality Bonus**: Up to 20% based on result quality
- **Early Completion**: Up to 15% for fast completion

### **Fee Distribution**
- **Block Producer**: 70% of gas fees
- **Token Burning**: 20% of gas fees
- **Treasury**: 10% of gas fees

## 🔧 Development

### **Project Structure**
```
blockchain/
├── src/
│   ├── lib.rs          # Core blockchain logic
│   ├── main.rs         # Main node entry point
│   ├── ai_mining.rs    # AI mining module interface
│   └── ai_rewards.rs   # Rewards module interface
├── modules/
│   ├── ai-mining/      # AI mining implementation
│   └── ai-rewards/     # Rewards system implementation
├── Cargo.toml          # Project configuration
└── test_modules.rs     # Testing and demonstration
```

### **Building Modules**
```bash
# Build specific module
cargo build -p ai-mining
cargo build -p ai-rewards

# Run tests
cargo test

# Check code
cargo check
```

### **Adding New Features**
1. **Extend data structures** in the respective modules
2. **Add API endpoints** in `src/lib.rs`
3. **Implement business logic** in the module files
4. **Update tests** in `test_modules.rs`

## 🧪 Testing

### **Run All Tests**
```bash
cargo test
```

### **Test Specific Modules**
```bash
# Test AI mining functionality
cargo run --bin test_modules

# Test blockchain operations
cargo test --package laxaum-node
```

### **Integration Testing**
The project includes comprehensive testing for:
- ✅ AI task creation and management
- ✅ Miner registration and operations
- ✅ Reward calculations and distribution
- ✅ Blockchain state management
- ✅ API endpoint functionality

## 🌐 Network Configuration

### **Default Settings**
- **Port**: 9944
- **Block Time**: 6 seconds
- **Max Transactions per Block**: Unlimited
- **CORS**: Enabled for all origins
- **WebSocket**: Enabled for real-time updates

### **Customization**
Modify the configuration in `src/lib.rs`:
```rust
// Change port
warp::serve(routes).run(([127, 0, 0, 1], YOUR_PORT))

// Change block time
tokio::time::sleep(tokio::time::Duration::from_secs(YOUR_BLOCK_TIME))
```

## 🔒 Security Features

- **Input validation** for all API endpoints
- **Transaction verification** before processing
- **Reputation-based** miner selection
- **Quality scoring** for task results
- **Automatic account creation** with default balances

## 🚧 Roadmap

### **Phase 1 (Current)**
- ✅ Basic blockchain functionality
- ✅ AI mining system
- ✅ Reward distribution
- ✅ REST API endpoints

### **Phase 2 (Planned)**
- 🔄 Peer-to-peer networking
- 🔄 Consensus mechanism
- 🔄 Smart contract support
- 🔄 Cross-chain bridges

### **Phase 3 (Future)**
- 🔮 Advanced AI model support
- 🔮 Decentralized storage
- 🔮 Governance mechanisms
- 🔮 Enterprise features

## 🤝 Contributing

1. **Fork** the repository
2. **Create** a feature branch
3. **Implement** your changes
4. **Add tests** for new functionality
5. **Submit** a pull request

### **Development Guidelines**
- Follow Rust coding standards
- Add comprehensive documentation
- Include unit tests for new features
- Update the README for new endpoints

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🙏 Acknowledgments

- **Rust Community** for the excellent language and ecosystem
- **Substrate Framework** for blockchain design inspiration
- **AI/ML Community** for computational task insights
- **Open Source Contributors** for their valuable feedback

## 📞 Support

- **Issues**: Create an issue on GitHub
- **Discussions**: Use GitHub Discussions
- **Documentation**: Check the code comments and this README

---

**🚀 Ready to mine the future of AI? Start your Laxaum node today!**
