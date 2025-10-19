#!/usr/bin/env bash

cargo build --release
sudo cp -rfv target/release/passgen /usr/local/bin
