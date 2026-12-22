#!/usr/bin/bash
# Extracts the translatable text into locale/bigblocks.pot and merges it into
# every locale/<language>.po.
set -euo pipefail

cd -- "${BASH_SOURCE[0]%/*}/.."
template=locale/bigblocks.pot
common=(--add-location=file --from-code=UTF-8 --package-name=bigblocks
	--copyright-holder=BigCommunity
	--msgid-bugs-address=https://github.com/big-comm/bigblocks/issues
	--add-comments=Translators --output="$template")
xgettext --language=Rust --keyword=tr --keyword=ntr:1,2 "${common[@]}" src/*.rs
xgettext --join-existing "${common[@]}" \
	usr/share/applications/org.communitybig.bigblocks.desktop \
	usr/share/metainfo/org.communitybig.bigblocks.metainfo.xml
for catalog in locale/*.po; do
	msgmerge --quiet --update --backup=none --add-location=file "$catalog" "$template"
done
