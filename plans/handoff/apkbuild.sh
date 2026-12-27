S=C:/doclip-scratch
bash $S/v4.sh > $S/v5.log 2>&1; echo DONE >> $S/v5.log
export CARGO_TARGET_DIR="$S/cargo-target" CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=6 DOCLIP_ALLOW_DEBUG_SIGNING=1
export ANDROID_HOME="$LOCALAPPDATA\\PatrimonioAndroid\\sdk"
cd C:/dev/doclip-wt/mobile && { time cmd //c "mobile\\build-apk.bat"; echo "bat $?"; echo DONE; } > $S/apk.log 2>&1
