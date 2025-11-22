#!/bin/bash

# TIA MVP - Mainnet Deployment Script
# Deploys all canisters to Internet Computer mainnet

echo "🚀 TIA MVP - MAINNET Deployment"
echo "================================"
echo ""
echo "⚠️  WARNING: This will deploy to IC MAINNET"
echo "⚠️  Make sure you have cycles and correct identity!"
echo ""
read -p "Continue? (yes/no): " confirm

if [ "$confirm" != "yes" ]; then
    echo "Deployment cancelled"
    exit 0
fi

# Check identity
echo ""
echo "Current identity:"
dfx identity whoami
ADMIN_PRINCIPAL=$(dfx identity get-principal)
echo "Admin Principal: $ADMIN_PRINCIPAL"
echo ""
read -p "Is this correct? (yes/no): " identity_confirm

if [ "$identity_confirm" != "yes" ]; then
    echo "Please switch to correct identity with: dfx identity use <name>"
    exit 0
fi

echo ""
echo "📦 Building optimized canisters..."
dfx build --network ic

echo ""
echo "💰 Checking cycles..."
dfx wallet --network ic balance

echo ""
echo "🎯 Deploying to mainnet..."

# Deploy KIP WASM
echo ""
echo "Deploying kip-wasm..."
dfx deploy --network ic kip-wasm --argument "(principal \"$ADMIN_PRINCIPAL\")" --with-cycles 1000000000000

# Deploy Vector DB Memory
echo ""
echo "Deploying vector-db-memory..."
dfx deploy --network ic vector-db-memory --with-cycles 1000000000000

# Deploy Vector DB Skills
echo ""
echo "Deploying vector-db-skills..."
dfx deploy --network ic vector-db-skills --argument "(principal \"$ADMIN_PRINCIPAL\")" --with-cycles 1000000000000

echo ""
echo "✅ All canisters deployed to mainnet!"
echo ""
echo "🆔 Canister IDs (SAVE THESE):"
echo "kip-wasm: $(dfx canister --network ic id kip-wasm)"
echo "vector-db-memory: $(dfx canister --network ic id vector-db-memory)"
echo "vector-db-skills: $(dfx canister --network ic id vector-db-skills)"

echo ""
echo "🧪 Running quick smoke tests..."

# Test KIP WASM
echo "Testing kip-wasm..."
dfx canister --network ic call kip-wasm get_user_count

# Test Vector DB Memory
echo "Testing vector-db-memory..."
dfx canister --network ic call vector-db-memory get_stats

# Test Vector DB Skills
echo "Testing vector-db-skills..."
dfx canister --network ic call vector-db-skills get_stats

echo ""
echo "✨ Mainnet deployment complete!"
echo ""
echo "Add these canister IDs to your .env file and frontend config"
