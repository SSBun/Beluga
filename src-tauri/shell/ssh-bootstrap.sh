# Invoked as one constant sh -c command. Keep the PTY stdin for ZLE.
set -eu
command -v zsh >/dev/null || { echo 'beluga ssh: zsh is required on this host.' >&2; exit 127; }
work=$(mktemp -d /tmp/beluga-zsh.XXXXXXXX) || exit 1
trap 'rm -f "$work/.zshrc"; rmdir "$work" 2>/dev/null || :' EXIT
cat > "$work/.zshrc" <<'BELUGA_EOF'
# BELUGA_REMOTE_ZSH
BELUGA_EOF
export BELUGA_ORIGINAL_ZDOTDIR=${ZDOTDIR:-$HOME} BELUGA_SSH_DIR=$work ZDOTDIR=$work
exec zsh -i
