# Only remove the private file created by the bootstrap, never a user rc file.
if [[ $ZDOTDIR == /tmp/beluga-zsh.???????? && $ZDOTDIR == "$BELUGA_SSH_DIR" ]]; then
  command rm -f -- "$BELUGA_SSH_DIR/.zshrc"
  command rmdir -- "$BELUGA_SSH_DIR" 2>/dev/null
fi
unset BELUGA_SSH_DIR
export ZDOTDIR="$BELUGA_ORIGINAL_ZDOTDIR"
unset BELUGA_ORIGINAL_ZDOTDIR
[[ -r $ZDOTDIR/.zshrc ]] && source "$ZDOTDIR/.zshrc"

# Use the remote completion system for quoting, commands and paths. Do not
# create a dump or accept insecure completion directories on a fresh shell.
if (( ! $+functions[compdef] )); then
  autoload -Uz compinit
  compinit -i -D || return 1
fi
case $(bindkey '^I') in
  *' expand-or-complete'|*' undefined-key') bindkey '^I' complete-word ;;
esac
