#!/bin/bash

## configure these for your environment
PKG="main"                                    # cargo package name
TARGET="x86_64-unknown-linux-gnu"            # remote target
ASSETS=("Rocket.toml")                       # starting with just Rocket.toml

# Add directories if they exist
if [ -d "static" ]; then
  ASSETS+=("static")
fi

if [ -d "templates" ]; then
  ASSETS+=("templates")
fi

BUILD_DIR="target/${TARGET}/release"         # cargo build directory

## ensure target toolchain is present
rustup target add $TARGET

## create target directory if not present
if [ ! -d "$BUILD_DIR" ]; then
    mkdir -p "$BUILD_DIR"
fi

## cross-compile
cargo zigbuild --target $TARGET --release

## bundle
tar -cvzf "${PKG}.tar.gz" "${ASSETS[@]}" -C "${BUILD_DIR}" "${PKG}"
