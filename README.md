# ⌨️ KeyboardEcho: Mechanical Soul for Your System

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&pause=1000&color=FFFFFF&center=true&vCenter=true&width=435&lines=Mechanical+Switch+Feel;Zero+Latency+Performance;Pure+Black+Minimal+UI;The+Soul+of+Typing" alt="Typing Animation" />
</p>

**Experience the satisfying click-clack of premium mechanical switches—regardless of what keyboard you're using.**

KeyboardEcho is a professional, high-performance mechanical keyboard sound emulator. It's not just an app; it's an auditory upgrade for your typing experience. Built with a 🦀 **Rust backend** for zero-latency and a ⚛️ **React frontend** for elite aesthetics.

---

## ✨ Preview

<div align="center">
  <img src="public/preview.png" alt="KeyboardEcho Preview" width="300px" />
  <br/>
  <em>"Pure. Minimal. Professional."</em>
</div>

---

## 🚀 Installation & Setup

KeyboardEcho is built on **Tauri v2**, making it incredibly lightweight and fast. Follow these steps to get your echoes running:

### 1️⃣ Prerequisites
Make sure you have the following installed:
*   **Node.js** (v18+) 🟢
*   **Rust & Cargo** 🦀

### 2️⃣ Clone & Install
```bash
git clone https://github.com/your-username/keyboard-echo.git
cd keyboard-echo
npm install
```

---

## 💻 Platform Specifics

### 🍎 macOS (Optimized)
> [!IMPORTANT]
> **Accessibility Permissions Needed**: Because we capture global keyboard events, you must grant KeyboardEcho Accessibility permissions in *System Settings > Privacy & Security*.

### 🪟 Windows
*   **System Tray**: App lives in the bottom-right tray.
*   **Performance**: Ultra-low CPU usage.

### 🐧 Linux
*   Install development libraries:
    ```bash
    sudo apt-get install libdbus-1-dev libasound2-dev libx11-dev libxtst-dev
    ```

---

## 🛠️ Built with Elite Tech
*   **Backend**: 100% Rust-native `rodio` audio engine.
*   **Frontend**: Next.js 15, Framer Motion, Tailwind CSS.
*   **Design**: "Pure Black" minimalist aesthetic with Glassmorphism.

---

## 🎯 How to Build for Production

Ready to package KeyboardEcho for your machine? Run:
```bash
npm run tauri build
```
Your installer will be waiting in:
`src-tauri/target/release/bundle/`

---

<div align="center">
  <h3>Built for Typists, by Typists. ⌨️✨</h3>
</div>
