# Shared by both shells. Moop rewrites this file at every start: use ~/.bashrc for changes.

ls() {
  command ls --color=auto "$@" && return
  set -- $?
  # Apps may not look into most system folders, and the bare error doesn't say so.
  [ -r . ] || echo "Android keeps $PWD private. Your files are in ~ and ~/phone." >&2
  return "$1"
}
alias ll='ls -lh'
alias la='ls -lhA'
alias grep='grep --color=auto'

# Java is a separate, large download. The function steps aside once it is there.
java() { _moop_java java "$@"; }
javac() { _moop_java javac "$@"; }
_moop_java() {
  if [ -n "$PREFIX" ] && [ -x "$PREFIX/bin/$1" ]; then
    command "$@"
  elif [ -n "$PREFIX" ]; then
    echo "Java isn't installed yet. To install it, run: pkg install openjdk-21" >&2
    return 127
  else
    echo "Java isn't installed yet. First install the developer tools in Moop's Settings, then run: pkg install openjdk-21" >&2
    return 127
  fi
}
