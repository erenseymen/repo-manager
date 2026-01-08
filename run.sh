#!/bin/bash
# Run the Repo Manager application

cd "$(dirname "$0")/src"
python3 main.py "$@"
