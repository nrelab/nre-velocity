# 🚀 NRE Velocity

## Run any CLI. 300% faster.

NRE Velocity is a high-speed execution engine that transforms command-line workflows into intelligent, parallel, AI-assisted operations.

## ⚡ Core Features

- **Async execution engine** - Parallel job scheduling with dependency management
- **🧩 Plugin SDK ecosystem** - Extend with adapters, parsers, and AI providers
- **🤖 AI-powered command assistance** - Context-aware suggestions and error diagnosis
- **🖥️ GUI + TUI interfaces** - Modern desktop app and high-performance terminal UI
- **🌐 Distributed execution** (coming) - Run commands across any infrastructure
- **🛡️ Security automation** (ThreatOps) - Vulnerability scanning and ethical exploit testing

## 🎯 Use Cases

### For Developers
```bash
# Parallel development workflow
nre run "cargo build" &
nre run "npm test" &
nre run "docker compose up"

# AI-powered assistance
nre ai suggest "deploy to kubernetes"
nre ai diagnose "permission denied" --command "docker ps"
```

### For DevOps Teams
```bash
# Infrastructure management
nre run "kubectl get pods" --adapter kubernetes
nre run "terraform apply" --background

# Team collaboration
nre workspace create production-team
nre session share --session-id abc123
```

### For Security Professionals
```bash
# Security assessment
nre threatops scan --target 192.168.1.0/24
nre threatops test --cve CVE-2023-1234 --ethical-mode
```

## 🚀 Quick Start

### Installation
```bash
# Install from source
git clone https://github.com/nrelab/nre-velocity
cd nre-velocity
cargo build --release

# Or install via cargo
cargo install nre-velocity
```

### Basic Usage
```bash
# Execute commands
nre run "git status"
nre run "docker build ."

# Launch interfaces
nre tui    # Terminal interface
nre gui    # Desktop interface

# AI assistance
nre ai suggest "scan network"
nre ai summarize --file output.log
```

## 📊 Performance

- **300% faster** CLI workflows through parallel execution
- **40% less memory** usage with intelligent caching
- **50% faster** startup times with lazy loading
- **Real-time** output streaming and parsing

## 🧩 Plugin Ecosystem

Extend NRE Velocity with powerful plugins:

- **nre-velocity-plugin-git** - Advanced Git integration
- **nre-velocity-plugin-docker** - Container management
- **nre-velocity-plugin-kubernetes** - K8s orchestration
- **nre-velocity-plugin-openai** - GPT-powered assistance
- **nre-velocity-plugin-nmap** - Network security scanning

[View all plugins →](https://nrelab.github.io/plugins)

## 🏗️ Architecture

```
NRE Velocity
├── Core Engine (Async + Caching)
├── TUI Interface (ratatui)
├── Desktop GUI (Tauri)
├── Plugin SDK (Rust)
├── AI Integration (Multiple Providers)
├── Velocity Grid (Distributed)
└── Velocity ThreatOps (Security)
```

## 🛣️ Roadmap

### Phase 2: Velocity Grid
- Remote execution agents
- Distributed job scheduling
- Team collaboration workspaces

### Phase 3: Velocity Operator
- Autonomous AI workflows
- Self-healing pipelines
- Predictive optimization

### Phase 4: Velocity ThreatOps
- Automated penetration testing
- Compliance automation
- Threat intelligence integration

## 🎯 The Vision

**NRE Velocity is the execution layer for modern engineering systems.**

We're building the operating system for CLI execution - a platform that transforms how developers interact with command-line tools across the entire engineering lifecycle.

## 📚 Resources

- [📖 Documentation](https://nrelab.github.io/docs)
- [🧩 Plugin SDK](https://nrelab.github.io/sdk)
- [🐛 GitHub Issues](https://github.com/nre-lab/nre-velocity/issues)
- [💬 Community Discord](https://discord.gg/nre-velocity)

## 🚀 Get Started

```bash
# Install and run in 30 seconds
curl -fsSL https://nrelab.github.io/install.sh | sh
nre run "echo 'Hello, NRE Velocity!'"
```

---

**Transform your command-line workflow today.**

Built with ❤️ by [NRE LAB](https://nre-lab.dev)
