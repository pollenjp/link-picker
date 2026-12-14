#!/usr/bin/env bash
# shellcheck shell=bash
#
# .github/scripts/release-notes.sh の試験。一時のフォルダに Cargo.toml・CHANGELOG.md・script の写しを置いて流す。
#
#   bash tests/release-notes.test.sh
#
# SC2319: check が受けるのは、前の行の [[ ]] の $? (確かめた条件の結果) そのもの。
# SC2016: CHANGELOG の見本の ` と $ は、広げずに字のまま使う。
# shellcheck disable=SC2319,SC2016

set -u -o pipefail

here=$(
	cd -- "$(dirname "$0")" &>/dev/null || exit
	pwd -P
)
script="${here}/../.github/scripts/release-notes.sh"
tmp=$(mktemp -d)
trap 'rm -rf "${tmp}"' EXIT

pass=0
fail=0

# check <名前> <終了コード (0 なら通った)> [<詳しく>]
check() {
	if [[ $2 == 0 ]]; then
		pass=$((pass + 1))
		echo "  ok   $1"
	else
		fail=$((fail + 1))
		echo "  FAIL $1"
		[[ -n ${3:-} ]] && printf '%s\n' "$3" | sed 's/^/       /'
	fi
	return 0
}

# make_repo <版> <CHANGELOG.md の中身>: 一時の repo を作り、そのパスを出す
make_repo() {
	local dir
	dir=$(mktemp -d "${tmp}/repo.XXXXXX")
	mkdir -p "${dir}/.github/scripts"
	cp "${script}" "${dir}/.github/scripts/release-notes.sh"
	# 別の表の version は読まない
	printf '[package]\nname = "x"\nversion = "%s"\n\n[dependencies.foo]\nversion = "9.9.9"\n' "$1" >"${dir}/Cargo.toml"
	printf '%s' "$2" >"${dir}/CHANGELOG.md"
	echo "${dir}"
}

# run_notes <repo> [<tag>]: out・err・rc に結果を置く
run_notes() {
	local dir=$1
	shift
	out=$(bash "${dir}/.github/scripts/release-notes.sh" "$@" 2>"${tmp}/err")
	rc=$?
	err=$(<"${tmp}/err")
}

changelog='# Changelog

## Unreleased

- not yet released

## 0.1.0 — 2026-12-15

The first
release.

- **Bold.** A long item
  that wraps.
  - a nested item
- 日本語の項目 (記号 `<x>` と \ も)

```text
a
  b
```

## 0.0.9 — 2026-12-01

- an item of 0.0.9
'

want_changes='## Changes

The first release.

- **Bold.** A long item that wraps.
  - a nested item
- 日本語の項目 (記号 `<x>` と \ も)

```text
a
  b
```
'

echo '## tags'
repo=$(make_repo 0.1.0 "${changelog}")
run_notes "${repo}" v0.1.0
check 'tag v<version> passes' "${rc}" "${err}"
run_notes "${repo}" v0.1.0-rc.1
check 'tag v<version>-<pre-release> passes' "${rc}" "${err}"
run_notes "${repo}"
check 'no tag passes (the check of pull requests)' "${rc}" "${err}"
for tag in v0.2.0 0.1.0 v0.1.0- v0.1.00 v0.1; do
	run_notes "${repo}" "${tag}"
	[[ ${rc} == 1 && -z ${out} && ${err} == *"the tag ${tag} "* ]]
	check "tag of another version fails: ${tag}" $? "rc=${rc} out=${out} err=${err}"
done

echo '## the section'
run_notes "${repo}" v0.1.0
changes=${out%%'## Assets'*}
[[ ${changes} == "${want_changes}"$'\n' ]]
check 'the section, with wrapped lines joined and code kept' $? "got:
${changes}"
[[ ${out} != *'not yet released'* && ${out} != *'item of 0.0.9'* ]]
check 'notes keep to the section of the version' $? "${out}"
[[ ${out} == *'日本語の項目 (記号 `<x>` と \ も)'* ]]
check 'notes keep non-ASCII text' $? "${out}"
assets=${out#*$'## Assets\n\n'}
[[ ${assets} == 'See the [README]'* && ${assets} != *$'\n'* && ${assets} == *'.sha256` file.' ]]
check 'the assets paragraph is one line' $? "${assets}"
[[ ${assets} == *'%LOCALAPPDATA%\Programs\link-picker'* ]]
check 'the assets paragraph keeps its backslashes' $? "${assets}"

repo=$(make_repo 0.2.0 "${changelog}")
run_notes "${repo}" v0.2.0
[[ ${rc} == 1 && -z ${out} && ${err} == *'no section "## 0.2.0'* ]]
check 'a version without a section fails' $? "rc=${rc} out=${out} err=${err}"

repo=$(make_repo 0.1.0 $'# Changelog\n\n## 0.1.0 — 2026-12-15\n\n\n## 0.0.9 — 2026-12-01\n\n- old\n')
run_notes "${repo}"
[[ ${rc} == 1 && -z ${out} ]]
check 'an empty section fails' $? "rc=${rc} out=${out} err=${err}"

repo=$(make_repo '' "${changelog}")
run_notes "${repo}"
[[ ${rc} == 1 && ${err} == *'no version'* ]]
check 'a Cargo.toml without a version fails' $? "rc=${rc} err=${err}"

echo
echo "pass=${pass} fail=${fail}"
((fail == 0))
