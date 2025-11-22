#!/bin/bash

# TIA MVP - Local Deployment Script
# Deploys all canisters to local dfx replica

echo "🚀 TIA MVP - Local Deployment"
echo "=============================="

# Check if dfx is running
if ! dfx ping > /dev/null 2>&1; then
    echo "❌ dfx replica not running"
    echo "Starting dfx replica..."
    dfx start --background --clean
    sleep 5
fi

echo ""
echo "📦 Building canisters..."
dfx build

echo ""
echo "🎯 Deploying canisters..."

# Get your principal (admin)
ADMIN_PRINCIPAL=$(dfx identity get-principal)
echo "Admin Principal: $ADMIN_PRINCIPAL"

# Deploy KIP WASM
echo ""
echo "Deploying kip-wasm..."
dfx deploy kip-wasm --argument "(principal \"$ADMIN_PRINCIPAL\")"

# Deploy Vector DB Memory
echo ""
echo "Deploying vector-db-memory..."
dfx deploy vector-db-memory

# Deploy Vector DB Skills
echo ""
echo "Deploying vector-db-skills..."
dfx deploy vector-db-skills --argument "(principal \"$ADMIN_PRINCIPAL\")"

echo ""
echo "✅ All canisters deployed!"
echo ""
echo "Canister IDs:"
dfx canister id kip-wasm
dfx canister id vector-db-memory
dfx canister id vector-db-skills

echo ""
echo "🧪 Running quick smoke tests..."

# Test KIP WASM
echo "Testing kip-wasm..."
dfx canister call kip-wasm get_user_count

# Test Vector DB Memory
echo "Testing vector-db-memory..."
dfx canister call vector-db-memory get_stats

# Test Vector DB Skills
echo "Testing vector-db-skills..."
dfx canister call vector-db-skills get_stats

echo ""
echo "✨ Local deployment complete!"
echo ""
echo "View candid UI:"
echo "http://127.0.0.1:4943/?canisterId=$(dfx canister id kip-wasm)"
