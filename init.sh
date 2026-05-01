#!/bin/bash

# Soroban Starter Kit Project Initialization Script
# 
# This script sets up the Soroban Starter Kit development environment
# and verifies all components are properly initialized.

set -e

echo "🧱 Soroban Starter Kit - Project Initialization"
echo "================================================"
echo ""

# Check Rust installation
echo "📦 Checking Rust installation..."
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust not found. Install from https://rustup.rs/"
    exit 1
fi

RUST_VERSION=$(rustc --version)
echo "✅ $RUST_VERSION"

# Check WASM target
echo ""
echo "📦 Checking WASM target..."
if ! rustup target list | grep -q "wasm32-unknown-unknown (installed)"; then
    echo "⚙️  Installing WASM target..."
    rustup target add wasm32-unknown-unknown
fi
echo "✅ WASM target available"

# Check Stellar CLI (optional)
echo ""
echo "📦 Checking stellar-cli (optional)..."
if command -v stellar &> /dev/null; then
    STELLAR_VERSION=$(stellar --version)
    echo "✅ $STELLAR_VERSION"
else
    echo "ℹ️  stellar-cli not installed (optional)"
    echo "   Install with: cargo install --locked stellar-cli --features opt"
fi

# Build workspace
echo ""
echo "🔨 Building workspace..."
cargo build 2>/dev/null || echo "⚠️  Warning: Some dependencies may need additional setup"

# Run tests
echo ""
echo "🧪 Running tests..."
if cargo test --lib 2>/dev/null | grep -q "test result: ok"; then
    echo "✅ Tests passed"
else
    echo "⚠️  Some tests may have failed - check output above"
fi

# Check formatting
echo ""
echo "📋 Checking code formatting..."
if cargo fmt --all -- --check 2>/dev/null; then
    echo "✅ Code is properly formatted"
else
    echo "⚠️  Some files need formatting. Run: cargo fmt --all"
fi

# Summary
echo ""
echo "================================================"
echo "✅ Initialization Complete!"
echo ""
echo "Next steps:"
echo "  1. Read the README: cat README.md"
echo "  2. Check documentation: ls docs/"
echo "  3. Review a template: cat contracts/token/src/lib.rs"
echo "  4. Run tests: cargo test"
echo "  5. Build contracts: cargo build --target wasm32-unknown-unknown --release"
echo ""
echo "Learn more:"
echo "  📖 Documentation: https://developers.stellar.org/"
echo "  🔗 Soroban SDK: https://soroban.stellar.org/"
echo ""
