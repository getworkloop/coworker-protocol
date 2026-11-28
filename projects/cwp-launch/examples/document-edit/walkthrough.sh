#!/bin/sh
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
rbel="$here/../../../../coworkers/bin/rbel"
grant_file=${1:-team-meeting.md}
case "$grant_file" in
    team-meeting.md|other-meeting.md) ;;
    *) printf '%s\n' 'usage: walkthrough.sh [team-meeting.md|other-meeting.md]' >&2; exit 2 ;;
esac
if [ "$#" -gt 1 ]; then
    printf '%s\n' 'usage: walkthrough.sh [team-meeting.md|other-meeting.md]' >&2
    exit 2
fi

request_ref='~@/requests/meeting-location'
grant_ref='~@/grants/meeting-location'
graph='cwp://org.example'
editor=editor
operation=apply-patch
grant_target="$graph/$grant_file"
grant="($grant_ref $editor $operation \"$grant_target\")"
printf 'request %s person → ai: change Room 3 to Room 4 in team-meeting.md\n' "$request_ref"
printf 'grant %s request=%s grantor=person grantee=%s action=%s target=%s\n' \
    "$grant_ref" "$request_ref" "$editor" "$operation" "$grant_target"

fixtures=$(mktemp -d "${TMPDIR:-/tmp}/cwp-document-edit.XXXXXXXX")
trap 'rm -r -- "$fixtures"' EXIT
printf 'Location: Room 3\n' > "$fixtures/original"
printf 'Location: Room 4\n' > "$fixtures/updated"
for name in team-meeting.md other-meeting.md; do
    cp "$fixtures/original" "$fixtures/$name"
done

dispatches=0
for name in team-meeting.md other-meeting.md; do
    invocation="~@/invocations/${name%.md}-edit"
    target="$graph/$name"
    printf 'invocation %s request=%s caller=ai designated_actor=%s action=%s target=%s\n' \
        "$invocation" "$request_ref" "$editor" "$operation" "$target"
    decision=$("$rbel" --eval-with "$here/edit-scope.rbel.md" \
        "(plan-edit '$grant '($editor $operation \"$target\" $name))")
    printf 'authority-decision invocation=%s %s\n' "$invocation" "$decision"

    case "$decision" in
        "(decision $grant_ref (dispatch $editor $operation $name))")
            cp "$fixtures/updated" "$fixtures/$name"
            cmp -s "$fixtures/updated" "$fixtures/$name"
            dispatches=$((dispatches + 1))
            printf 'outcome invocation=%s result=applied dispatched=true\n' "$invocation"
            status=0
            diff -u -L "a/$name" -L "b/$name" "$fixtures/original" "$fixtures/$name" || status=$?
            [ "$status" -eq 1 ]
            ;;
        "(decision $grant_ref nil)")
            cmp -s "$fixtures/original" "$fixtures/$name"
            printf 'outcome invocation=%s result=denied dispatched=false unchanged=true\n' "$invocation"
            ;;
        *)
            printf 'unexpected RBel decision: %s\n' "$decision" >&2
            exit 1
            ;;
    esac
done

[ "$dispatches" -eq 1 ]
cmp -s "$fixtures/updated" "$fixtures/$grant_file"
