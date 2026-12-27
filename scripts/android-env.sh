# Source this to point cargo at the Android NDK. Works from Git Bash on Windows, Linux and macOS.
: "${ANDROID_HOME:?Set ANDROID_HOME to your Android SDK}"
_sdk=${ANDROID_HOME//\\//}
_ndk=$(ls -d "$_sdk"/ndk/* | sort -V | tail -1)
_bin=$(ls -d "$_ndk"/toolchains/llvm/prebuilt/*/bin | head -1)
case "$(uname -s)" in MINGW*|MSYS*) _cmd=.cmd _exe=.exe ;; *) _cmd= _exe= ;; esac
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$_bin/aarch64-linux-android29-clang$_cmd"
export CC_aarch64_linux_android="$_bin/aarch64-linux-android29-clang$_cmd"
export AR_aarch64_linux_android="$_bin/llvm-ar$_exe"
export PATH="$PATH:$HOME/.cargo/bin"
