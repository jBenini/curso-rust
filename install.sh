#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

KEEP_TARGET=false
RUN_AFTER=false

for arg in "$@"; do
  case "$arg" in
    --keep-target) KEEP_TARGET=true ;;
    --run) RUN_AFTER=true ;;
    -h|--help|--ajuda)
      echo "Uso: ./install.sh [--run] [--keep-target]"
      echo "  --run          Inicia o curso automaticamente após compilar"
      echo "  --keep-target  Mantém a pasta target/ após a compilação"
      exit 0
      ;;
    *)
      echo "Opção desconhecida: $arg" >&2
      exit 1
      ;;
  esac
done

# Garante ~/.cargo/bin no PATH caso o rustup tenha sido instalado recentemente
if [ -d "$HOME/.cargo/bin" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

echo "🦀 Academia Rust — Instalador Nativo"
echo "--------------------------------------------------"

# Detecta CPU para informar ao usuário
CPU_NAME="Desconhecida"
if [ -r /proc/cpuinfo ]; then
  CPU_NAME="$(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2- | sed 's/^[[:space:]]*//' || true)"
elif command -v sysctl >/dev/null 2>&1; then
  CPU_NAME="$(sysctl -n machdep.cpu.brand_string 2>/dev/null || true)"
fi
ARCH="$(uname -m)"
OS="$(uname -s)"
echo "Sistema:     $OS ($ARCH)"
echo "Processador: ${CPU_NAME:-$ARCH}"

# Verifica se o Rust/Cargo está instalado
if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
  echo ""
  echo "⚠️  Rust (cargo/rustc) não encontrado nesta máquina."
  if [ -t 0 ] && command -v curl >/dev/null 2>&1; then
    read -r -p "Deseja instalar o Rust automaticamente via rustup agora? [S/n] " resp
    case "${resp:-S}" in
      [SsYy]*)
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        export PATH="$HOME/.cargo/bin:$PATH"
        ;;
      *)
        echo "Instale o Rust em https://rustup.rs e execute ./install.sh novamente."
        exit 1
        ;;
    esac
  else
    echo "Instale o Rust com:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo "Depois execute ./install.sh novamente."
    exit 1
  fi
fi

echo "Toolchain:   $(rustc --version)"
echo ""
echo "🔨 Compilando curso-rust otimizado para este processador..."

# Compila com instruções nativas da CPU local (com fallback seguro para o padrão)
if ! RUSTFLAGS="-C target-cpu=native" cargo build --release; then
  echo "⚠️  Compilação com target-cpu=native falhou; tentando com alvo padrão..."
  cargo build --release
fi

cp -f target/release/curso-rust ./curso-rust
chmod +x ./curso-rust

echo "🧪 Validando o binário gerado..."
./curso-rust --ajuda >/dev/null

if [ "$KEEP_TARGET" = false ]; then
  rm -rf target
fi

echo ""
echo "✅ Instalação concluída com sucesso!"
echo "   Binário pronto em: $SCRIPT_DIR/curso-rust"
echo ""
echo "Para iniciar o curso, execute:"
echo "  ./curso-rust"

if [ "$RUN_AFTER" = true ]; then
  exec ./curso-rust
fi
