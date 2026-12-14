#!/bin/bash
export PATH=/home/zotiak/.nvm/versions/node/v22.22.2/bin:/usr/bin:/bin
cd /mnt/c/Users/brent/Projects/tia-mvp/frontend
npm ci --no-audit --no-fund
npm run build
