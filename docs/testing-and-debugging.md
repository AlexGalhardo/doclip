# Testes e Depuração (Windows 10 + Android)

## Controle de Memória (PC 8 GB RAM)

Nunca rode `cargo test` ou `cargo build` de dois alvos em paralelo no Windows. Execute sequencialmente com `-j 1`:

```powershell
# 1. Desktop
cmd /c "set PATH=%USERPROFILE%\.cargo\bin;%PATH% && if exist %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat call %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat && cd /d C:\dev\vault\desktop && cargo fmt --check && cargo test -j 1"

# 2. Web (frontend + backend)
cmd /c "set PATH=%USERPROFILE%\.bun\bin;%USERPROFILE%\.cargo\bin;%PATH% && if exist %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat call %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat && cd /d C:\dev\vault\web && bun run build && cargo fmt --check && cargo test -j 1"

# 3. Mobile (host tests)
cmd /c "set PATH=%USERPROFILE%\.cargo\bin;%PATH% && if exist %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat call %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat && cd /d C:\dev\vault\mobile && cargo fmt --check && cargo test -j 1"
```

## Ambiente Android (`cargo apk2`)

`mobile/build-apk.bat` detecta automaticamente JDK 17, Android SDK e Android NDK r30 em `%LOCALAPPDATA%\PatrimonioAndroid\` (ou variáveis `JAVA_HOME`, `ANDROID_HOME`, `ANDROID_NDK_ROOT`).
