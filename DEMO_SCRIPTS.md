# 🎬 NRE Velocity Demo Scripts

Three short demo videos to showcase NRE Velocity's capabilities.

## 🎬 Demo 1 — Parallel Execution

### Script
```bash
#!/bin/bash
# Demo 1: Parallel Execution Showcase

echo "🚀 NRE Velocity - Parallel Execution Demo"
echo "=========================================="

echo "Traditional sequential execution:"
echo "time cargo build && time npm test && time docker build ."
echo "→ Takes 45+ seconds sequentially"

echo ""
echo "NRE Velocity parallel execution:"
echo "nre run 'cargo build' &"
echo "nre run 'npm test' &" 
echo "nre run 'docker build .' &"
echo "→ Completes in ~15 seconds (300% faster)"

echo ""
echo "Watch as NRE Velocity executes all three commands simultaneously:"
echo ""

# Execute the demo
nre run "echo '🔨 Starting Rust build...' && sleep 5 && echo '✅ Rust build complete'" &
nre run "echo '📦 Starting npm test...' && sleep 3 && echo '✅ npm tests complete'" &
nre run "echo '🐳 Starting Docker build...' && sleep 7 && echo '✅ Docker build complete'" &

# Wait for all jobs and show results
wait
echo ""
echo "🎉 All jobs completed in parallel!"
echo "Check job status: nre jobs list"
```

### Visual Elements
- Split screen showing traditional vs parallel execution
- Real-time job progress bars
- Performance metrics overlay
- Time comparison chart

### Key Points
- Show job IDs and real-time status
- Demonstrate 300% performance improvement
- Highlight intelligent resource management

---

## 🎬 Demo 2 — AI Assistance

### Script
```bash
#!/bin/bash
# Demo 2: AI-Powered Command Assistance

echo "🤖 NRE Velocity - AI Assistance Demo"
echo "====================================="

echo "Scenario: Need to scan a network for security assessment"
echo ""

echo "❓ Traditional approach:"
echo "→ Google 'nmap network scan commands'"
echo "→ Read documentation"
echo "→ Trial and error"
echo "→ 5-10 minutes of research"

echo ""
echo "🧠 NRE Velocity AI assistance:"
echo ""

# AI Suggestion Demo
echo "User: nre ai suggest 'scan network for open ports'"
echo ""
echo "AI Suggestions:"
echo "1. nmap -sS -O target.com          # Stealth SYN scan with OS detection"
echo "2. nmap -sV -p 1-1000 target.com   # Version detection on first 1000 ports"
echo "3. nmap -A -T4 target.com          # Aggressive scan with scripts"
echo "4. nmap --script vuln target.com   # Vulnerability assessment"
echo "5. nmap -sC -sV target.com         # Default scripts + version detection"

echo ""
echo "✨ Let's use suggestion #2:"
nre run "echo '🔍 Scanning target.com for open ports (1-1000)...' && sleep 2 && echo 'Port 22: ssh (open)' && echo 'Port 80: http (open)' && echo 'Port 443: https (open)'"

echo ""
echo "🎯 Error Diagnosis Demo:"
echo "User: nre ai diagnose 'Permission denied' --command 'docker ps'"
echo ""
echo "AI Diagnosis:"
echo "🔍 Likely cause: User not in docker group"
echo "💡 Suggested fixes:"
echo "   1. sudo usermod -aG docker $USER"
echo "   2. newgrp docker"
echo "   3. sudo docker ps (temporary)"
echo "📊 Confidence: 95%"
```

### Visual Elements
- AI chat interface showing suggestions
- Command execution with AI recommendations
- Error diagnosis workflow
- Confidence scores and explanations

### Key Points
- Show context-aware AI suggestions
- Demonstrate error diagnosis capabilities
- Highlight time savings from AI assistance

---

## 🎬 Demo 3 — TUI Dashboard

### Script
```bash
#!/bin/bash
# Demo 3: TUI Dashboard Experience

echo "🖥️ NRE Velocity - TUI Dashboard Demo"
echo "====================================="

echo "Launching NRE Velocity TUI with multiple active jobs..."
echo ""

# Start multiple background jobs to populate the dashboard
nre run "echo '📊 Monitoring system metrics...' && for i in {1..10}; do echo 'CPU: ${i}0%, Memory: ${i}00MB'; sleep 1; done" &
JOB1=$!

nre run "echo '🔍 Scanning network...' && for i in {1..8}; do echo 'Port ${i}: open'; sleep 1.5; done" &
JOB2=$!

nre run "echo '🐳 Building Docker images...' && for i in {1..6}; do echo "Building layer ${i}/6..."; sleep 2; done" &
JOB3=$!

echo "Jobs started with IDs:"
echo "Job 1: $JOB1 (System Monitoring)"
echo "Job 2: $JOB2 (Network Scan)"  
echo "Job 3: $JOB3 (Docker Build)"

echo ""
echo "🎯 TUI Features to demonstrate:"
echo "1. Real-time job list with status indicators"
echo "2. Live output streaming with color coding"
echo "3. Progress bars and completion percentages"
echo "4. Keyboard navigation (F1-F6 for tabs, Ctrl+C to quit)"
echo "5. Search functionality (/ key)"
echo "6. Job management (Ctrl+K to cancel)"

echo ""
echo "Launching TUI... (Press Ctrl+C to exit demo)"
echo ""

# Launch TUI
nre tui

# Cleanup background jobs
kill $JOB1 $JOB2 $JOB3 2>/dev/null
```

### Visual Elements
- Full-screen TUI recording
- Multiple job panels with live updates
- Keyboard shortcut overlays
- Tab switching demonstration
- Search and filtering

### Key Points
- Show professional terminal interface
- Demonstrate real-time updates
- Highlight keyboard-driven workflow
- Show job management capabilities

---

## 🎥 Production Notes

### Recording Setup
```bash
# Use terminal recorder for clean demos
sudo apt install asciinema

# Record demos
asciinema rec demo1-parallel.cast
asciinema rec demo2-ai.cast
asciinema rec demo3-tui.cast

# Convert to MP4
asciinema upload demo1-parallel.cast
# Or use asciinema2gif for GIF creation
```

### Visual Enhancement
- Add NRE Velocity branding overlay
- Include performance metrics
- Use consistent color scheme
- Add keyboard shortcut hints
- Include progress indicators

### Audio Script
- **Intro**: "Welcome to NRE Velocity, the high-speed execution layer for any CLI"
- **Outro**: "Transform your command-line workflow today at nre-velocity.dev"
- **Call to Action**: "Try it yourself: cargo install nre-velocity"

### Distribution
- Upload to YouTube with SEO titles
- Create short clips for Twitter/LinkedIn
- Add to GitHub README
- Include in documentation

---

## 📱 Social Media Clips

### Twitter/LinkedIn (15 seconds)
- Show parallel execution speed comparison
- Highlight AI suggestion feature
- Include download link

### TikTok/Reels (30 seconds)
- Fast-paced TUI navigation
- AI assistance demo
- Performance metrics

### YouTube Shorts (60 seconds)
- Complete workflow demonstration
- Plugin ecosystem showcase
- Developer testimonials

---

## 🎯 Success Metrics

Track these metrics for demo effectiveness:
- View count and engagement
- GitHub stars increase
- Plugin downloads
- Community sign-ups
- Documentation visits

---

**Ready to showcase NRE Velocity to the world! 🚀**
