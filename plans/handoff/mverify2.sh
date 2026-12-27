M=C:/doclip-scratch
until grep -q ^DONE $M/mobile-verify.log; do sleep 5; done
{ bash $M/mcargo.sh fmt --check; echo "fmt $?"; bash $M/mcargo.sh clippy --locked -j 6 --all-targets -- -D warnings; echo "clippy $?"; echo DONE; } > $M/mobile-verify2.log 2>&1
