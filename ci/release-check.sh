#!/usr/bin/env bash
# The release gate (G-32). .github/workflows/release.yml runs it. --workflow
# reads release.yml and t2.yml, which release.yml calls (D-57).
# Usage: bash ci/release-check.sh              the gate of a release
#        (name check R-655, device records R-636)
#        bash ci/release-check.sh --workflow   no image leaves a build (R-654, D-56)
#        bash ci/release-check.sh --self-test  test both, then check the workflow
set -euo pipefail

cd "$(dirname "$0")/.."
images=deploy/images.sh
record=docs/release/name-check.md
devices=docs/devices.json
adapters=crates/adapters
workflow=.github/workflows/release.yml
called=.github/workflows/t2.yml
# The only call of a workflow that release.yml can have.
call=./.github/workflows/t2.yml

# Commands, actions and permissions that can send an image or a file out. Each
# pattern, and each word of a group, has a line in self_test_push.
q="\"'\\"                  # in brackets: a quote or a backslash
end='([^[:alnum:]_./-]|$)' # after a word
# The text between two words. It stops at a comment at the end of a line: a "#"
# after a space. A "#" in an argument, as in "${f#./}", does not stop it.
gap='([^#]|[^[:space:]]#)*'
patterns=(
  "(docker|podman|buildah|nerdctl)${gap}[[:space:]$q](push|copy|login|save|export)$end"
  # These programs are for work with registries: any use.
  '(skopeo|crane|oras|regctl)'
  "imagetools[[:space:]$q]+create"
  '--push([^[:alnum:]_-]|$)'
  '(--|\.)cache-to' # also as "--set x.cache-to" of bake
  # The output of a build. $loads takes the one permitted form out first.
  "(docker|podman|buildah|nerdctl)${gap}[[:space:]$q](build|bake|bud|b)[$q]*[[:space:]](${gap}[[:space:]$q])?(-[qD]*o|--output)"
  '\.output\+?=' # "--set x.output" of bake
  "outputs[$q]*[[:space:]]*:[[:space:]]*[^[:space:]{#]"
  ",[[:space:]]*[$q]*dest[$q]*[[:space:]]*[=:]"
  "type[$q]*[[:space:]]*[=:][[:space:]]*[$q]*(registry|(oci|tar|local)$end)"
  "push[$q]*[[:space:]]*[=:][[:space:]]*[$q]*(true|1|t$end)"
  'upload-[a-z-]*artifact'
  'login-action'
  'build-push-action'
  'action-gh-release'
  "gh([[:space:]$q]+-$gap)?[[:space:]$q]+release" # options can come between
  'secrets[[:space:]]*[].:[),}]'
  'github[[:space:]]*\.[[:space:]]*token'
  "github[[:space:]]*\[[[:space:]$q]+token"
  'toJSON[[:space:]]*\([[:space:]]*github[[:space:]]*\)' # it holds the token
  # The first colon is that of the line number.
  ":.*:[[:space:]]*[$q]*write([^[:alnum:]_-]|\$)"
  'write-all'
  'pull_request'
)
forbidden=$(
  IFS='|'
  echo "${patterns[*]}"
)
# An output that only loads the image into the local Docker.
loads="(-[qD]*o|--output|\.output\+?=)[[:space:]=$q]*type=docker$end"

fail() {
  echo "FAIL: $*"
  return 1
}

# check_name <record file>: a person has signed the trademark check.
check_name() {
  local file=$1 text line
  [ -f "$file" ] || fail "$file is not there; see docs/release/README.md" || return 1
  text=$(tr -d '\r' <"$file")
  for line in 'Name: Yardwarden' 'Result: clear' \
    'Signed-by: [^<[:space:]][^<]*' 'Date: [0-9]{4}-[0-9]{2}-[0-9]{2}'; do
    grep -qxE "$line" <<<"$text" || fail "$file has no line '$line'" || return 1
  done
  if grep -qiE '^Signed-by: *(todo|tbd|none|n/a|-+) *$' <<<"$text"; then
    fail "$file is not signed"
  fi
}

# check_devices <records file> <Cargo.toml> <adapters folder>: the records have
# the format of G-C8, and each adapter that is not in the list "experimental"
# has a passed test of this major and minor version (R-636).
check_devices() {
  python3 -I -c '
import datetime, json, math, os, re, sys, tomllib

records_file, cargo_file, folder = sys.argv[1:]

def fail(text):
    sys.exit(f"FAIL: {records_file}: {text}")

def release(version):
    found = isinstance(version, str) and re.fullmatch(r"([0-9]+)\.([0-9]+)\.[0-9]+", version)
    return (int(found[1]), int(found[2])) if found else None

def text(value):
    return isinstance(value, str) and value.strip() != ""

try:
    with open(cargo_file, "rb") as f:
        version = tomllib.load(f)["workspace"]["package"]["version"]
    names = {e.name for e in os.scandir(folder) if e.is_dir()}
except (OSError, ValueError, KeyError) as e:
    sys.exit(f"FAIL: cannot read the version or the adapters: {e!r}")
current = release(version)
if current is None or not names:
    sys.exit(f"FAIL: no version in {cargo_file} or no adapter in {folder}")

try:
    with open(records_file, "rb") as f:
        data = json.load(f)
except (OSError, ValueError) as e:
    fail(f"cannot read it: {e}; see docs/release/README.md")
if not (isinstance(data, dict) and set(data) == {"experimental", "records"}
        and all(isinstance(v, list) for v in data.values())):
    fail("needs the two lists \"experimental\" and \"records\", and no other key")

for name in data["experimental"]:
    if not (isinstance(name, str) and name in names):
        fail(f"\"experimental\" has {name!r}, which is not a folder of {folder}")

keys = {"adapter", "device", "version", "date", "result", "map_difference", "tester"}
passed = set()
for number, r in enumerate(data["records"], 1):
    def bad(what):
        fail(f"record {number}: {what}")
    if not (isinstance(r, dict) and set(r) == keys):
        bad("needs these keys and no other: " + ", ".join(sorted(keys)))
    if not (isinstance(r["adapter"], str) and r["adapter"] in names):
        bad(f"adapter is not a folder of {folder}")
    if not (text(r["device"]) and text(r["tester"])):
        bad("device and tester must be names")
    if release(r["version"]) is None:
        bad("version must be <major>.<minor>.<patch>")
    try:
        day = datetime.date.fromisoformat(r["date"]).isoformat()
    except (TypeError, ValueError):
        day = None
    if day != r["date"]:
        bad("date must be a day, as YYYY-MM-DD")
    if r["result"] not in ("pass", "fail"):
        bad("result must be pass or fail")
    difference = r["map_difference"]
    if not (type(difference) in (int, float) and math.isfinite(difference) and difference >= 0):
        bad("map_difference must be a number, 0 or more")
    if r["result"] == "pass":
        if difference > 2.0:
            bad("a pass has a map_difference of 2.0 at most (R-114)")
        if release(r["version"]) == current:
            passed.add(r["adapter"])

missing = sorted(names - passed - set(data["experimental"]))
if missing:
    fail(f"no passed test of version {current[0]}.{current[1]} for: " + ", ".join(missing))
' "$@"
}

# gate <name record> <records file> <Cargo.toml> <adapters folder>
gate() {
  check_name "$1" && check_devices "$2" "$3" "$4"
}

# code <file>: the lines that are not comments, with their numbers. A line that
# ends with a backslash is one text with the next line, under the first number.
code() {
  awk '
    function out() { if (text != "") print start ":" text; text = "" }
    { sub(/\r$/, "") }
    /^[[:space:]]*#/ { out(); next }
    {
      if (text == "") start = NR
      text = text $0
      if (!sub(/\\$/, "", text)) out()
    }
    END { out() }
  ' "$1"
}

# search: the numbered lines of stdin that have a forbidden text.
search() {
  sed -E "s#$loads#\\2#g" | grep -iE -e "$forbidden" || true
}

# check_push <file>...: no forbidden text.
check_push() {
  local file found rc=0
  for file in "$@"; do
    found=$(code "$file" | search)
    [ -z "$found" ] || fail "$file can send or keep an image: $found" || rc=1
  done
  return "$rc"
}

# parsed <workflow file> [<permitted call>]: the file as YAML reads it. This shows what the text
# does not: folded, plain and quoted text over lines, and quoted keys. It prints
# "<line>:<text>" for the search, and "!<line>: <text>" for a broken rule.
parsed() {
  ruby -ryaml -e '
    Map = Psych::Nodes::Mapping
    def text(node)
      node.value if node.is_a?(Psych::Nodes::Scalar)
    end

    def comment?(line)
      line =~ /\A\s*#/
    end

    def walk(node, jobs)
      if text(node)
        text(node).each_line do |line|
          puts "#{node.start_line + 1}:#{line.chomp}" unless comment?(line)
        end
      end
      if node.is_a?(Map)
        node.children.each_slice(2) do |key, value|
          name = text(key)
          word = text(value).to_s.chomp
          at = key.start_line + 1
          puts "#{at}:#{name}: #{word}" unless word.include?("\n") || comment?(word)
          # A new action needs a review here: it can upload without a command.
          # A job, not a step, can have the one permitted call.
          if name == "uses" && word !~ %r{\Aactions/(checkout|setup-node|cache)@v[0-9]+\z} &&
              !(word == ARGV[1] && jobs.include?(node))
            puts "!#{at}: an action that is not permitted: #{word}"
          end
          # The outputs of a job are a map. Those of a build can keep an image.
          if name == "outputs" && !value.is_a?(Map)
            puts "!#{at}: outputs that are not those of a job"
          end
          # The only cache is that of the test programs.
          if name == "path" && word != ".devteam/cache/tools"
            puts "!#{at}: a path other than the test programs: #{word}"
          end
          if name == "permissions" && !(value.is_a?(Map) &&
              value.children.each_slice(2).all? { |k, v| text(k) == "contents" && text(v) == "read" })
            puts "!#{at}: more permissions than contents: read"
          end
        end
      end
      node.children.to_a.each { |child| walk(child, jobs) }
    end

    documents = YAML.parse_stream(File.read(ARGV[0], encoding: "UTF-8")).children
    top = documents.first && documents.first.children[0]
    jobs = []
    if top.is_a?(Map)
      top.children.each_slice(2) do |key, value|
        jobs = value.children.each_slice(2).map(&:last) if text(key) == "jobs" && value.is_a?(Map)
      end
    end
    documents.each { |document| walk(document, jobs) }
    limited = top.is_a?(Map) && top.children.each_slice(2).any? do |key, value|
      text(key) == "permissions" && value.is_a?(Map) && !value.children.empty?
    end
    puts "!1: the workflow does not limit its permissions" unless limited
  ' "$@"
}

# check_workflow <workflow file> [<permitted call>]
check_workflow() {
  local file=$1 read found rc=0
  [ -f "$file" ] || fail "$file is not there" || return 1
  check_push "$file" || rc=1
  read=$(parsed "$@") || fail "$file does not parse as YAML" || return 1
  found=$(grep -v '^!' <<<"$read" | search)
  [ -z "$found" ] || fail "$file can send or keep an image: $found" || rc=1
  found=$(grep '^!' <<<"$read" || true)
  [ -z "$found" ] || fail "$file breaks a rule of the workflow: $found" || rc=1
  return "$rc"
}

workflow_and_images() {
  local rc=0
  check_workflow "$workflow" "$call" || rc=1
  check_workflow "$called" || rc=1
  if [ -f "$images" ]; then
    check_push "$images" || rc=1
  fi
  return "$rc"
}

# check_push refuses each line of the first list and accepts each of the second.
self_test_push() {
  local line f="$tmp/lines"
  # shellcheck disable=SC2016 # The workflow text has ${{ }} as it is.
  for line in 'docker push x/y' 'podman push x/y' 'buildah push x/y' 'nerdctl push x/y' \
    'docker compose -f c.yml push' 'buildah copy x/y' 'docker login' 'docker save x -o x.tar' \
    'docker export x' 'docker "push" x/y' "docker 'push' x/y" "sh -c 'docker push;'" 'skopeo sync a b' \
    'crane cp a b' 'oras attach x/y f' 'regctl image mod x/y' 'docker buildx imagetools create -t x/y a' \
    'docker buildx build --push .' 'docker buildx build "--push" .' \
    'docker buildx build --cache-to type=gha .' 'docker buildx build -o type=registry .' \
    'docker buildx build --output type="registry" .' 'output: [{ type = "registry" }]' '- type: registry' \
    'docker buildx build -o type=image,name=x/y,push=true .' '-o type=image,push=1' \
    '-o type=image,push=t' '--set "*.push=TRUE"' 'push: true' "push: 'true'" '{"push": true}' \
    '-o type=image,push=\"true\"' '- uses: actions/upload-artifact@v4' '- uses: docker/login-action@v3' \
    '- uses: docker/build-push-action@v6' '- uses: softprops/action-gh-release@v2' \
    'run: gh release create v1' 'run: echo ${{ secrets.TOKEN }}' "\${{ secrets['TOKEN'] }}" \
    'secrets: inherit' '${{ toJSON(secrets) }}' 'run: echo ${{ github.token }}' "\${{ github['token'] }}" \
    'packages: write' 'packages: "write"' 'permissions: { packages: write}' 'permissions: write-all' \
    'pull_request_target:' 'docker \push x/y' 'docker buildx imagetools "create" -t x/y a' \
    'docker buildx bake --push' 'docker buildx bake --set "*.cache-to=type=gha"' '{"type": "registry"}' \
    'type = "registry"' '-o type=image,push=t,name=x/y' 'push = true' \
    '- uses: actions/upload-pages-artifact@v3' 'gh "release" create v1' '${{ secrets }}' \
    '${{ toJSON( secrets ) }}' '${{ env[secrets] }}' "\${{ format('{0}', secrets, 1) }}" \
    '{packages:write}' 'gh -R o/r release create v1' 'gh --repo=o/r release list' \
    'gh "-R" o/r release list' '${{ github .token }}' '${{ github. token }}' "\${{ github ['token'] }}" \
    "\${{ github[ 'token' ] }}" '${{ toJSON(github) }}' '${{ toJSON ( github ) }}' \
    $'docker compose -f a.yml \\\n  -f b.yml \\\n  push' $'docker compose \\\r\n  push\r' \
    $'docker compose push \\' 'docker build -t x -o out .' 'podman build --output x .' \
    'buildah bud -oout' 'nerdctl build -qo out .' 'docker build -Do out .' 'docker buildx bake -o x' \
    'docker buildx b -o x' 'docker "build" "-o" x .' '--set x.output=out' '--set x.output+=out' \
    '- type: oci' 'type=tar' 'type = "local"' 'a,dest=x' 'a, "dest" : x' 'outputs: [x]' '"outputs" : x' \
    'docker build -o type=docker-x .' 'docker build -o type=docker,dest=x .' \
    'docker compose -f "${f#./}" push' 'docker buildx build https://a/b.git#main -o out' \
    'gh --repo="${r##*:}" release create v1' 'docker build "${d#./}" --output out' \
    'outputs:[x]' $'docker\rpush x/y' $'dock\\\ner push x/y' $'true\ndocker push x/y' $'docker push x/y\ntrue' \
    'docker build -o type=docker . && docker push x' 'docker push x && docker build -o type=docker .' \
    '--set "*.output=out"'; do
    printf '%s\n' "$line" >"$f"
    expect fail "line '$line'" check_push "$f"
  done
  for line in 'docker build -t x/y .' 'docker buildx build --load -o type=docker .' \
    'docker compose -f c.yml up -d' 'docker build -f deploy/save.Dockerfile .' 'push: false' '  push:' \
    '# docker push x/y' 'docker run x saved' 'docker run x save-dir' 'docker run x save_dir' \
    'docker run x save/dir' 'docker run x save.d' 'x.push=tar' 'x --pushed' 'docker run x autosave' \
    'key: cache-tools' 'gh pr view release' 'gh -R o/r pr list' 'gh -v # no release' 'write the notes' \
    'toJSON(github.event)' 'x --push-x' 'x --push_x' 'mode: writer' 'mode: write-only' 'mode: write_x' \
    $'docker ps \\\n\necho push' $'docker ps \\\n# a note\necho push' 'type: tarball' 'a,destination=x' \
    'dest=x.tar' 'outputs: {v: x}' 'outputs:' 'outputs: # none' 'docker build -qo type=docker .' \
    'docker build --output="type=docker,name=x" .' 'docker build . -o type=docker' \
    'docker buildx bake --set x.output=type=docker' 'docker buildx bake --set x.output+=type=docker' \
    'x imagetoolscreate' 'docker run x bash -o errexit' 'docker run x b,-o' 'x,mydest=y' \
    'types: registry' 'type: my-registry' 'pushed: true' 'push: untrue' 'a high-level release' \
    'x ghrelease' 'the secrets file)' 'github x.token' 'github.ref_token' 'github.x[ token' \
    'github[token' 'toJSONx(github)' 'toJSON(x.github)' 'mode: no-write' \
    'docker build -Do type=docker .' $'docker ps "a\\b"\necho push' '' $'true\ntrue' \
    'docker build -o type=docker -o type=docker .' 'docker run x xpush'; do
    printf '%s\n' "$line" >"$f"
    expect pass "line '$line'" check_push "$f"
  done
  printf 'true\ndocker compose \\\n  push\n' >"$f"
  line=$(check_push "$f" || true)
  expect pass "the number of the first line" grep -qF 'image: 2:docker compose' <<<"$line"
  printf 'true\n' >"$tmp/good"
  printf 'docker push x/y\n' >"$f"
  expect pass "two good files" check_push "$tmp/good" "$tmp/good"
  expect fail "a good file, then a bad one" check_push "$tmp/good" "$f"
  expect fail "a bad file, then a good one" check_push "$f" "$tmp/good"
}

# workflow_case <pass|fail> <lines>: the plain workflow with more lines.
workflow_case() {
  { cat "$tmp/plain.yml" && printf '%s\n' "$2"; } >"$tmp/case.yml"
  expect "$1" "workflow with '$2'" check_workflow "$tmp/case.yml"
}

# Each rule of check_workflow, and each form of YAML that splits a text.
self_test_workflow() {
  local lines out
  for lines in '      - run: docker push x/y' '      - uses: some/action@v1' \
    '      - uses: actions/cache/save@v4' '        path: images.tar' \
    '        path: .devteam/cache/tools-and-images' '      - "uses": some/action@v1' \
    '      - uses: some/action@v1 # uses: actions/checkout@v4' '      - uses: some/actions/checkout@v4' \
    '      - uses: actions/checkout@v4-next' '      - uses: actions/checkout@main' \
    '        "path": images.tar' '        path: images.tar # path: .devteam/cache/tools' \
    '    permissions: read-all' $'    permissions:\n      packages: read' \
    $'    permissions:\n      contents: none' '      - run: [' \
    $'      - run: >\n          docker compose -f a.yml\n          -f b.yml\n          push' \
    $'      - run: docker compose -f a.yml\n          push' \
    $'      - run: "docker compose\n          push"' $'      - run: \'docker compose\n          push\'' \
    $'      - with:\n          push:\n            true' \
    $'      - with:\n          packages: >-\n            write' \
    $'      - with:\n          push: >\n            true' \
    $'      - run: >\n          true\n\n          docker compose\n          push' \
    '        path: x/.devteam/cache/tools' '      - "secrets": inherit' \
    $'      - run: |\n          docker compose -f a.yml \\\n          -f b.yml \\\n          push' \
    $'      - with:\n          outputs:\n            - out' \
    $'      - run: >\n          docker build\n          -o out' '      - uses: actions/checkout@v' \
    $'      - run: >\n          docker compose\n          push # now' \
    $'      - run: >\n          ! docker compose\n          push' '    permissions: [contents, read]' \
    $'      - run: >\n          docker compose\n          push\n\n          true' \
    $'      - run: >\n          docker compose\n          push\n        name: x' \
    '        path: " .devteam/cache/tools"' \
    $'    permissions:\n      contents: read\n      packages: read' \
    $'    permissions:\n      actions: read\n      contents: read' \
    $'      - uses: actions/checkout@v4\n      - uses: some/action@v1' \
    $'      - uses: some/action@v1\n      - uses: actions/checkout@v4' \
    $'        path: .devteam/cache/tools\n        path: images.tar' \
    $'        path: images.tar\n        path: .devteam/cache/tools' \
    $'---\n- uses: some/action@v1\n---\na: b'; do
    workflow_case fail "$lines"
  done
  for lines in '      - uses: actions/setup-node@v10' \
    $'      - uses: actions/cache@v4\n        with:\n          path: .devteam/cache/tools' \
    $'      - run: |\n          # docker push x/y\n          true' \
    $'      - run: |\n          docker build .\n          echo push' \
    $'      - run: >\n          # docker push x/y' \
    $'      - run: |\n          true\n          # docker push x/y' $'    outputs:\n      v: x' \
    $'      - run: >\n          docker build\n          -o type=docker' '    permissions: {}' \
    $'    permissions:\n      contents: read\n      contents: read' \
    $'      - uses: actions/checkout@v4\n      - uses: actions/setup-node@v4' $'---\na: b' \
    $'    env:\n      reuses: a\n      uses-x: a\n      outputs-x: a\n      my-path: a\n      path-x: a\n      x-permissions: a\n      permissions-x: a\n      use: a\n      output: a\n      pat: a\n      a: uses\n      b: c'; do
    workflow_case pass "$lines"
  done
  for lines in '' 'x' $'jobs:\n  a:\n    permissions:\n      contents: read' $'permissions: {}\njobs: {}' \
    $'- permissions\n- contents: read' $'permission:\n  contents: read' $'x-permissions:\n  contents: read' \
    $'permissions-x:\n  contents: read'; do
    printf '%s\n' "$lines" >"$tmp/case.yml"
    expect fail "workflow '$lines'" check_workflow "$tmp/case.yml"
  done
  for lines in 'content: read' 'contents-x: read' 'x-contents: read' 'contents: rea' 'contents: read-all' \
    'contents: no-read'; do
    workflow_case fail "    permissions: {$lines}"
  done
  printf 'jobs: {}\npermissions:\n  contents: read\n' >"$tmp/case.yml"
  expect pass "permissions after another key" check_workflow "$tmp/case.yml"
  expect fail "no workflow file" check_workflow "$tmp/none.yml"
  out=$(check_workflow "$tmp/none.yml" || true)
  expect pass "the message for no file" grep -qF 'is not there' <<<"$out"
}

# expect <pass|fail> <label> <command>...  The command runs in a subshell, so
# that it cannot stop the self-test or change its count. A wrong result counts
# without fail(), which the gate uses.
expect() {
  local want=$1 label=$2 got=pass
  shift 2
  ("$@") >/dev/null 2>&1 || got=fail
  [ "$got" = "$want" ] || {
    echo "FAIL: self-test: $label: want $want, got $got"
    bad=1
  }
}

# signed <file> <result> <signer> <date>
signed() {
  printf 'Name: Yardwarden\nResult: %s\nSigned-by: %s\nDate: %s\n' "$2" "$3" "$4" >"$1"
}

# tested <version> <result> <difference>: one record of the adapter "one".
tested() {
  printf '{"adapter": "one", "device": "A board", "version": "%s", "date": "2030-01-31",' "$1"
  printf ' "result": "%s", "map_difference": %s, "tester": "A Person"}' "$2" "$3"
}

# device_case <pass|fail> <label> <records file text>: for version 1.0.0 and the
# adapters "one" and "two".
device_case() {
  printf '%s\n' "$3" >"$tmp/devices.json"
  expect "$1" "$2" check_devices "$tmp/devices.json" "$tmp/Cargo.toml" "$tmp/adapters"
}

# listed <record>...: "two" is experimental; "one" has these records.
listed() {
  local IFS=,
  printf '{"experimental": ["two"], "records": [%s]}' "$*"
}

self_test_devices() {
  local good two wrong d="$tmp/devices.json" change
  mkdir -p "$tmp/adapters/one" "$tmp/adapters/two"
  : >"$tmp/adapters/notes" # a file is not an adapter
  printf '[workspace.package]\nversion = "1.0.0"\n' >"$tmp/Cargo.toml"
  good=$(tested 1.0.0 pass 0.7)

  rm -f "$d"
  expect fail "no device records" check_devices "$d" "$tmp/Cargo.toml" "$tmp/adapters"
  signed "$tmp/record" clear "A Person" 2030-01-31
  expect fail "gate without device records" \
    gate "$tmp/record" "$d" "$tmp/Cargo.toml" "$tmp/adapters"
  device_case fail "records do not parse" '{"experimental": ['
  device_case fail "no list of records" '{"experimental": ["one", "two"]}'
  device_case pass "all experimental" '{"experimental": ["one", "two"], "records": []}'
  expect pass "gate with all records" \
    gate "$tmp/record" "$d" "$tmp/Cargo.toml" "$tmp/adapters"
  signed "$tmp/record" clear TODO 2030-01-31
  expect fail "gate without a signed name record" \
    gate "$tmp/record" "$d" "$tmp/Cargo.toml" "$tmp/adapters"
  device_case fail "unknown experimental adapter" \
    '{"experimental": ["one", "two", "six"], "records": []}'
  device_case pass "passed test" "$(listed "$good")"
  device_case pass "passed test of 1.0.3" "$(listed "$(tested 1.0.3 pass 0.7)")"
  device_case pass "difference of 0" "$(listed "$(tested 1.0.0 pass 0)")"
  device_case pass "difference of 2.0" "$(listed "$(tested 1.0.0 pass 2.0)")"
  device_case fail "difference of 2.1" "$(listed "$(tested 1.0.0 pass 2.1)")"
  device_case fail "no record" "$(listed)"
  device_case fail "only a failed test" "$(listed "$(tested 1.0.0 fail 3)")"
  device_case fail "only a test of 0.9.0" "$(listed "$(tested 0.9.0 pass 0.7)")"
  device_case pass "failed, then passed" "$(listed "$(tested 1.0.0 fail 3)" "$good")"
  device_case pass "passed, then failed" "$(listed "$good" "$(tested 1.0.0 fail 3)")"
  device_case fail "another key in the file" \
    '{"experimental": ["one", "two"], "records": [], "note": []}'
  device_case fail "a file as experimental adapter" \
    '{"experimental": ["one", "two", "notes"], "records": []}'
  device_case fail "records not a list" '{"experimental": ["one", "two"], "records": {}}'
  device_case fail "experimental not a list" \
    '{"experimental": {"one": 1, "two": 2}, "records": []}'
  device_case fail "only a test of 1.1.0" "$(listed "$(tested 1.1.0 pass 0.7)")"
  device_case fail "only a test of 2.0.0" "$(listed "$(tested 2.0.0 pass 0.7)")"
  device_case fail "endless difference" "$(listed "$good" "$(tested 1.0.0 fail Infinity)")"
  device_case pass "0.9.0, then 1.0.0" "$(listed "$(tested 0.9.0 pass 0.7)" "$good")"
  device_case pass "1.0.0, then 0.9.0" "$(listed "$good" "$(tested 0.9.0 pass 0.7)")"
  wrong=${good/pass/ok}
  device_case fail "a good record, then a wrong one" "$(listed "$good" "$wrong")"
  device_case fail "a wrong record, then a good one" "$(listed "$wrong" "$good")"
  device_case fail "an empty record" "$(listed '{}')"
  device_case fail "a record that is a number" "$(listed 1)"
  two=${good/one/two}
  device_case pass "experimental with a passed test" "{\"experimental\": [\"one\", \"two\"], \"records\": [$good]}"
  device_case pass "a record of each adapter" "{\"experimental\": [], \"records\": [$good, $two]}"
  device_case fail "no record of the first adapter" "{\"experimental\": [], \"records\": [$two]}"
  device_case fail "no record of the second adapter" "{\"experimental\": [], \"records\": [$good]}"
  for change in '{}' '{"records": []}' '{"experimental": ["one", "two"], "other": []}' \
    '{"experimental": [], "records": []}' '{"experimental": ["six"], "records": []}' \
    '{"experimental": ["six", "one", "two"], "records": []}' '{"experimental": [1], "records": []}'; do
    device_case fail "records '$change'" "$change"
  done
  # Each change makes one field of a good record wrong.
  for change in 's/"one"/"six"/' 's/"pass"/"ok"/' 's/1\.0\.0/1.0/' 's/01-31/02-30/' \
    's/A board//' 's/A board/ /' 's/A Person//' 's/2030-01-31/20300131/' 's/0\.7/"0.7"/' \
    's/0\.7/-3/' 's/0\.7/true/' 's/, "tester": "A Person"//' 's/}$/, "note": 1}/' \
    's/0\.7/-0.5/' 's/1\.0\.0/1.0./' 's/1\.0\.0/1.0.x/' 's/1\.0\.0/+1.0.0/' 's/1\.0\.0/1.+0.0/' \
    's/"one"/1/' 's/"A board"/1/' 's/"A Person"/1/' 's/1\.0\.0/1.0.0x/' 's/2030-01-31//' 's/"2030-01-31"/0/'; do
    device_case fail "record with $change" \
      "{\"experimental\": [\"one\", \"two\"], \"records\": [$(sed "$change" <<<"$good")]}"
  done
  printf 'raise SystemExit(1)\n' >"$tmp/json.py"
  PYTHONPATH=$tmp device_case pass "no module from PYTHONPATH" '{"experimental": ["one", "two"], "records": []}'
  expect fail "no Cargo.toml" check_devices "$d" "$tmp/none.toml" "$tmp/adapters"
  # Each number of a version can have more than one digit.
  printf '[workspace.package]\nversion = "10.10.10"\n' >"$tmp/Cargo.toml"
  device_case pass "version 10.10.10" "$(listed "$(tested 10.10.10 pass 0.7)")"
  # The version and the adapters of the workspace must be there.
  printf '[workspace.package]\nversion = "1.0"\n' >"$tmp/Cargo.toml"
  device_case fail "version 1.0 of the workspace" '{"experimental": ["one", "two"], "records": []}'
  rmdir "$tmp/adapters/one" "$tmp/adapters/two"
  printf '[workspace.package]\nversion = "1.0.0"\n' >"$tmp/Cargo.toml"
  device_case fail "no adapter folder" '{"experimental": [], "records": []}'
}

# The script itself, on a copy of the repository with sample files. The other
# cases call the functions and do not see a broken mode or a missing "set -e".
self_test_script() {
  local repo="$tmp/repo" s="$tmp/repo/ci/release-check.sh" file
  mkdir -p "$repo/ci" "$repo/.github/workflows" "$repo/deploy" "$repo/docs/release"
  cp ci/release-check.sh "$s"
  mkdir -p "$repo/crates/adapters/one"
  printf '[workspace.package]\nversion = "1.0.0"\n' >"$repo/Cargo.toml"
  printf '{"experimental": ["one"], "records": []}\n' >"$repo/docs/devices.json"
  expect fail "the gate with no name record" bash "$s"
  signed "$repo/docs/release/name-check.md" clear "A Person" 2030-01-31
  expect pass "the gate with all it needs" bash "$s"
  rm "$repo/docs/devices.json"
  expect fail "the gate with no device records" bash "$s"
  cp "$tmp/plain.yml" "$repo/.github/workflows/release.yml"
  cp "$tmp/plain.yml" "$repo/.github/workflows/t2.yml"
  printf 'true\n' >"$repo/deploy/images.sh"
  expect pass "--workflow" bash "$s" --workflow
  for file in .github/workflows/{release,t2}.yml deploy/images.sh; do
    cp "$repo/$file" "$tmp/kept"
    printf '      - run: docker push x/y\n' >>"$repo/$file"
    expect fail "--workflow with a push in $file" bash "$s" --workflow
    cp "$tmp/kept" "$repo/$file"
  done
  expect fail "an unknown mode" bash "$s" --gate
}

self_test() {
  local r="$tmp/record" w line
  bad=0
  expect fail "no record" check_name "$r"
  signed "$r" clear "A Person" 2030-01-31
  expect pass "signed record" check_name "$r"
  signed "$r" conflict "A Person" 2030-01-31
  expect fail "name not clear" check_name "$r"
  for line in "" " " "<your full name>" "A <name>" TODO tbd none n/a --; do
    signed "$r" clear "$line" 2030-01-31
    expect fail "signer '$line'" check_name "$r"
  done
  signed "$r" "clear, but not for all classes" "A Person" 2030-01-31
  expect fail "result with more text" check_name "$r"
  signed "$r" clear "A Person" 2030-01-31
  awk '{printf "%s\r\n", $0}' "$r" >"$r.crlf"
  expect pass "record with CRLF line ends" check_name "$r.crlf"
  for line in soon x030-01-31 2030-x1-31 2030-01-x1 2030-01-31x; do
    signed "$r" clear "A Person" "$line"
    expect fail "date '$line'" check_name "$r"
  done
  signed "$r" clear "Todor Petrov" 2030-01-31
  printf 'Old: Signed-by: todo\nSigned-by:\n' >>"$r"
  expect pass "a name that starts as todo, and notes" check_name "$r"
  printf 'Signed-by:  TODO\n' >>"$r"
  expect fail "a second signer that is TODO" check_name "$r"
  signed "$r" clear TODO 2030-01-31
  printf 'Signed-by: A Person\n' >>"$r"
  expect fail "a TODO, then a signer" check_name "$r"
  signed "$r" clear "A Person" 2030-01-31
  printf 'Signed-by: B Person\n' >>"$r"
  expect pass "two signers" check_name "$r"
  : >"$r"
  expect fail "an empty record" check_name "$r"
  printf 'Signed-by: TODO\nSigned-by: A Person\nName: Yardwarden\nResult: clear\nDate: 2030-01-31\n' >"$r"
  expect fail "a TODO on the first line" check_name "$r"
  printf 'Name: Another\nResult: clear\nSigned-by: A Person\nDate: 2030-01-31\n' >"$r"
  expect fail "record of another name" check_name "$r"

  printf 'permissions:\n  contents: read\njobs:\n  build:\n    steps:\n' >"$tmp/plain.yml"
  printf '      - uses: actions/checkout@v4\n' >>"$tmp/plain.yml"
  expect pass "plain workflow" check_workflow "$tmp/plain.yml"
  printf 'docker build -t x/y .\n' >"$tmp/images.sh"
  images=$tmp/images.sh expect pass "plain images.sh" workflow_and_images
  printf 'docker push x/y\n' >>"$tmp/images.sh"
  images=$tmp/images.sh expect fail "push in images.sh" workflow_and_images
  images=$tmp/none.sh expect pass "no images.sh" workflow_and_images
  self_test_workflow
  self_test_push

  # The one call of release.yml.
  w=$tmp/case.yml
  { cat "$tmp/plain.yml" && printf '    uses: %s\n' "$call"; } >"$w"
  expect pass "the call of t2.yml" check_workflow "$w" "$call"
  expect fail "a call from the called workflow" check_workflow "$w"
  { cat "$tmp/plain.yml" && printf '  a:\n    uses: x\n'; } >"$w"
  expect fail "the call of x with no permitted call" check_workflow "$w"
  for line in '    uses: ./.github/workflows/ci.yml' '    uses: a/b/.github/workflows/t2.yml@v1' \
    '    secrets: inherit' "      - uses: $call" "    uses: ${call%.yml}" $'  a:\n    uses: x' \
    "job: {a: {uses: $call}}" "x-jobs: {a: {uses: $call}}" "jobs-x: {a: {uses: $call}}"; do
    { cat "$tmp/plain.yml" && printf '%s\n' "$line"; } >"$w"
    expect fail "release workflow with '$line'" check_workflow "$w" "$call"
  done
  { cat "$tmp/plain.yml" && printf '    uses: %s\n  other:\n    runs-on: x\n' "$call"; } >"$w"
  expect pass "the call in the first of two jobs" check_workflow "$w" "$call"
  { cat "$tmp/plain.yml" && printf '  other:\n    uses: %s\n' "$call"; } >"$w"
  expect pass "the call in the second of two jobs" check_workflow "$w" "$call"
  for line in "$call a/b@v1" "a/b@v1 $call"; do
    { cat "$tmp/plain.yml" && printf '  a:\n    uses: %s\n  b:\n    uses: %s\n' "${line% *}" "${line#* }"; } >"$w"
    expect fail "calls of '$line'" check_workflow "$w" "$call"
  done
  { cat "$tmp/plain.yml" && printf 'defaults:\n  a:\n    uses: %s\n' "$call"; } >"$w"
  expect fail "the call outside the jobs" check_workflow "$w" "$call"
  printf 'permissions:\n  contents: read\njobs:\n- a\n- uses: %s\n' "$call" >"$w"
  expect fail "jobs that are a list" check_workflow "$w" "$call"
  { cat "$tmp/plain.yml" && printf '      - run: docker push x/y\n'; } >"$w"
  called=$w expect fail "push in the called workflow" workflow_and_images
  workflow=$w called=$tmp/plain.yml \
    expect fail "push in the release workflow" workflow_and_images

  self_test_devices
  self_test_script

  expect pass "the workflow of the repository" workflow_and_images
  # A v* tag runs the gate and a build-* tag does not (R-636).
  line=$(grep -B1 -x '        run: bash ci/release-check.sh' "$workflow" || true)
  expect pass "the gate of a v* tag only" grep -qF "if: startsWith(github.ref_name, 'v')" <<<"$line"
  [ "$bad" -eq 0 ] || (workflow_and_images) || true
}

case "${1:-}" in
"")
  gate "$record" "$devices" Cargo.toml "$adapters"
  echo "release-check: PASS"
  ;;
--workflow)
  workflow_and_images
  echo "release-check: workflow PASS"
  ;;
--self-test)
  tmp=$(mktemp -d)
  passed=0
  # Each end before the pass line is an error. Bash 3.2 gives the status 0 for
  # an unbound variable when there is an EXIT trap.
  trap 'rm -rf "$tmp"; [ "$passed" = 1 ] || exit 1' EXIT
  self_test
  # An explicit exit: it does not need "set -e".
  [ "$bad" -eq 0 ] || exit 1
  echo "release-check: self-test PASS"
  passed=1
  ;;
*)
  echo "usage: bash ci/release-check.sh [--workflow|--self-test]" >&2
  exit 2
  ;;
esac
