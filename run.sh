#!/bin/bash

# Run the Clash Clone game
# Use dynamic linking for faster compilation during development

echo "Starting Clash Clone..."
cargo run

# If you want to run in release mode for better performance:
# cargo run --release