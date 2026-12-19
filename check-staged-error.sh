#!/bin/sh
git stash push --quiet --keep-index
cargo check
git stash pop --quiet