# Builds and releases

The workflow `.github/workflows/release.yml` starts from a tag.

| Tag | Result |
| --- | --- |
| `build-<n>` | Private build of build step `<n>`: checks, audit, secret scan, images, stack tests |
| `v*` | The name check and the check of the device records, then the same steps |

The repository is public. The workflow sends no image to a registry, keeps none as an
artifact and publishes no release (D-56). The images are lost when the job ends.
`bash ci/release-check.sh --workflow` checks this.

## Name check

A `v*` job stops until `docs/release/name-check.md` records the trademark check of the
name (R-655). A person does the check and writes the file. An agent must not write it.

The file has these four lines, each with no other text on the line. Add your notes on
other lines.

```
Name: Yardwarden
Result: clear
Signed-by: <your full name>
Date: <YYYY-MM-DD>
```

If the result is not `clear`, do not write `Result: clear`. To test the record, run
`bash ci/release-check.sh`.

## Device records

A `v*` job also stops until `docs/devices.json` has a passed test of each adapter that is
not in the list `experimental` (R-636). A person tests the adapter on the real device and
records the result. An agent must not write a record.

```
{"experimental": ["hailo"],
 "records": [{"adapter": "nvidia", "device": "<name>", "version": "1.0.0", "date": "YYYY-MM-DD",
              "result": "pass", "map_difference": 0.7, "tester": "<name>"}]}
```

| Field | Value |
| --- | --- |
| `experimental` | Folder names in `crates/adapters/` |
| `adapter` | A folder name in `crates/adapters/` |
| `version` | The release version at the test. Its major and minor numbers must agree with the version in `Cargo.toml` |
| `result` | `pass` or `fail` |
| `map_difference` | mAP points between the device and the CPU adapter, 0 or more; at most 2.0 for a `pass` |

The file has no other keys. `bash ci/release-check.sh` checks the name record and then the
device records.

## Not in the workflow yet

Coverage, mutation testing, the PostgreSQL store tests and the browser test are not part
of a build. Run them from `ci.yml` before you set the tag.
