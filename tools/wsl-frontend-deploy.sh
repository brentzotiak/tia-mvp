#!/bin/bash
set -e
export PATH=/home/zotiak/.local/share/dfx/bin:/usr/bin:/bin
export DFX_WARNING=-mainnet_plaintext_identity
mkdir -p /home/zotiak/tia-fe-deploy/frontend
cp /mnt/c/Users/brent/Projects/tia-mvp/dfx.json /home/zotiak/tia-fe-deploy/dfx.json
cp /mnt/c/Users/brent/Projects/tia-mvp/canister_ids.json /home/zotiak/tia-fe-deploy/canister_ids.json
cp -a /mnt/c/Users/brent/Projects/tia-mvp/frontend/dist /home/zotiak/tia-fe-deploy/frontend/dist
cd /home/zotiak/tia-fe-deploy
dfx deploy tia-staging --network ic --identity tia-secure
dfx deploy tia-frontend --network ic --identity tia-secure
