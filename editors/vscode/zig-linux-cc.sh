#!/bin/sh
# Links the Lohk extension's Linux programs, built for x86_64-unknown-linux-musl, with zig as the C linker.
exec zig cc -target x86_64-linux-musl "$@"
