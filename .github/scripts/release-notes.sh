#!/usr/bin/env bash
# shellcheck shell=bash
#
# Release の本文を出す: CHANGELOG.md のその版の節と、成果物の説明。tag の workflow (release.yml) が下書きの Release に
# 渡す。release-notes.yml が PR ごとに (tag なしで) 流すので、節の無い版は tag を打つ前に落ちる。
#
#   bash .github/scripts/release-notes.sh [<tag>]
#
# 版は Cargo.toml の [package] の version。次のときは落ちる (終了コード 1。わけは stderr に出し、stdout には何も出さない):
# Cargo.toml に版が無い・tag (渡したとき) が v<版> でも v<版>-<pre-release> (v0.1.0-rc.1 など) でもない・CHANGELOG.md に
# 中身のある節 "## <版> — <日付>" が無い。
#
# GitHub は Release の本文の改行をそのまま出すので、段落と項目の折り返した行はつなぐ。ブロックを始める行 (項目・見出し・
# 引用・表の行・HTML) は行のまま残し、code block の中は変えない。

set -eu -o pipefail

root=$(
	cd -- "$(dirname "$0")/../.." &>/dev/null || exit
	pwd -P
)

die() {
	echo "release-notes.sh: $*" >&2
	exit 1
}

# cargo_version <Cargo.toml>: [package] の表の version
cargo_version() {
	awk '
		/^\[/ { table = $0; next }
		table == "[package]" && /^version *= *"/ { sub(/^version *= *"/, ""); sub(/".*/, ""); print; exit }
	' "$1"
}

version=$(cargo_version "${root}/Cargo.toml")
[[ -n ${version} ]] || die "Cargo.toml has no version in its [package] table"

if (($# > 0)); then
	case $1 in
	"v${version}" | "v${version}-"?*) ;;
	*) die "the tag $1 is neither v${version} nor v${version}-<pre-release> (${version} is the version in Cargo.toml)" ;;
	esac
fi

# "## <版> …" と次の "## " の見出しの間の行 (前後の空行を除く)
section=$(awk -v version="${version}" '
	/^## / { if (found) exit; found = ($2 "" == version ""); next }
	found { line[++n] = $0; if ($0 ~ /[^ \t]/) { if (!first) first = n; last = n } }
	END { for (i = first; first && i <= last; i++) print line[i] }
' "${root}/CHANGELOG.md")
[[ -n ${section} ]] || die "CHANGELOG.md has no section \"## ${version} — <date>\", or it is empty"

# unwrap: 段落と項目の折り返した行をつなぐ (頭の説明)
unwrap() {
	awk '
		function flush() { if (buf != "") print buf; buf = "" }
		/^[ \t]*```/ { flush(); fence = !fence; print; next }
		fence { print; next }
		/^[ \t]*$/ { flush(); print ""; next }
		/^[ \t]*([-*+] |[0-9]+[.)] |#|>|\||<)/ { flush(); buf = $0; if ($0 ~ /^[ \t]*#/) flush(); next }
		{ if (buf != "") { sub(/^[ \t]+/, ""); buf = buf " " $0 } else buf = $0 }
		END { flush() }
	'
}

{
	printf '## Changes\n\n%s\n\n' "${section}"
	cat <<'EOF'
## Assets

See the [README](https://github.com/pollenjp/link-picker#readme) for installation.
`link-picker-windows-x64.msi` is the per-user installer (no administrator rights; not signed): it installs link-picker
into `%LOCALAPPDATA%\Programs\link-picker`, registers it as a browser and adds it to the Start menu, with the parts you
choose. `link-picker-windows-x64.zip` holds the same files (`link-picker.exe`, the READMEs and the license), for
`link-picker.exe install`. Each asset has a `.sha256` file.
EOF
} | unwrap
