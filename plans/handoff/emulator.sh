export MSYS_NO_PATHCONV=1
ADB=$(cygpath -m "$LOCALAPPDATA/Android/Sdk")/platform-tools/adb.exe
M="C:/doclip-scratch/mob"
shot(){ "$ADB" exec-out screencap -p > "$M/$1.png"; }
tap(){ "$ADB" shell input tap $1 $2; sleep ${3:-1}; }
