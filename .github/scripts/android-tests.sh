#!/usr/bin/env bash
set -euo pipefail

TOOLCHAIN="$ANDROID_NDK_LATEST_HOME/toolchains/llvm/prebuilt/linux-x86_64"
export CC_x86_64_linux_android="$TOOLCHAIN/bin/x86_64-linux-android24-clang"
export CXX_x86_64_linux_android="$TOOLCHAIN/bin/x86_64-linux-android24-clang++"
export AR_x86_64_linux_android="$TOOLCHAIN/bin/llvm-ar"
export RANLIB_x86_64_linux_android="$TOOLCHAIN/bin/llvm-ranlib"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$TOOLCHAIN/bin/x86_64-linux-android24-clang"

REMOTE_DIR=/data/local/tmp/xmp-test
adb shell "rm -rf $REMOTE_DIR && mkdir -p $REMOTE_DIR/src/tests $REMOTE_DIR/tmp"
adb push src/tests/fixtures "$REMOTE_DIR/src/tests/"

cat <<'EOF' > /tmp/adb-runner.sh
#!/usr/bin/env bash
set -euo pipefail
bin="$1"
shift
name="$(basename "$bin")"
remote_dir=/data/local/tmp/xmp-test
adb push "$bin" "$remote_dir/$name" >/dev/null
adb shell "chmod +x $remote_dir/$name"
status=0
adb shell "LD_LIBRARY_PATH=$remote_dir CARGO_MANIFEST_DIR=$remote_dir TMPDIR=$remote_dir/tmp $remote_dir/$name $*" || status=$?
adb shell "rm -f $remote_dir/$name" >/dev/null 2>&1 || true
exit "$status"
EOF
chmod +x /tmp/adb-runner.sh
export CARGO_TARGET_X86_64_LINUX_ANDROID_RUNNER=/tmp/adb-runner.sh

# Verify default c++_shared build on the emulator
adb push "$TOOLCHAIN/sysroot/usr/lib/x86_64-linux-android/libc++_shared.so" "$REMOTE_DIR/libc++_shared.so"
cargo test --target x86_64-linux-android --lib

# Verify --all-features (including stl_static) runs without libc++_shared.so
adb shell "rm -f $REMOTE_DIR/libc++_shared.so"
cargo test --target x86_64-linux-android --all-targets --all-features
