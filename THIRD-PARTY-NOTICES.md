# Third-party notices

yardwarden has the licence AGPL-3.0-only (`LICENSE`). This file lists each dependency with its licence.
`tools/archtest/tests/repo.rs` compares it with the lock files.

No file of this repository is a copy of Frigate code (ST-48).

## Programs

`ci/tools.lock` gives the version and the source of each one.

| Licence | Packages |
| --- | --- |
| EPL-2.0 OR BSD-3-Clause | mosquitto |
| GPL-3.0-or-later | ffmpeg, ffprobe |
| MIT | actionlint, go2rtc, onnxruntime |

## Rust packages (`Cargo.lock`)

| Licence | Packages |
| --- | --- |
| (Apache-2.0 OR MIT) AND BSD-3-Clause | encoding_rs |
| (MIT OR Apache-2.0) AND Unicode-3.0 | unicode-ident, unicode-normalization, unicode-properties |
| 0BSD | quoted_printable |
| 0BSD OR MIT OR Apache-2.0 | adler2 |
| Apache-2.0 | borsh-derive, mqttbytes-core-next, rumqttc-core-next, rumqttc-v5-next, sync_wrapper, zopfli |
| Apache-2.0 AND ISC | ring |
| Apache-2.0 OR BSL-1.0 | ryu |
| Apache-2.0 OR BSL-1.0 OR MIT | whoami |
| Apache-2.0 OR GPL-2.0-only | self_cell |
| Apache-2.0 OR ISC OR MIT | hyper-rustls, rustls, rustls-native-certs |
| Apache-2.0 OR MIT | atomic-waker, autocfg, base16ct, base64ct, bit-set, bit-vec, chacha20poly1305, cmov, const-oid, crypto-bigint, ctutils, der, ed25519, elliptic-curve, equivalent, event-listener, fastrand, find-crate, fluent, fluent-bundle, fluent-langneg, fluent-syntax, flume, fnv, idna_adapter, indexmap, intl-memoizer, intl_pluralrules, keccak, kem, ml-kem, module-lattice, multiversion_no_op, p256, p384, p521, parking, phc, pin-project, pin-project-internal, pin-project-lite, pkcs8, poly1305, portable-atomic, portable-atomic-util, primefield, primeorder, rustc-hash, sec1, secrecy, signature, simd_cesu8, spki, utf8_iter, utf8parse, utf_types, uuid, wnaf, x-wing, zeroize, zeroize_derive |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | linux-raw-sys, rustix, wasi, wasip2, wit-bindgen |
| BSD-2-Clause OR Apache-2.0 OR MIT | zerocopy, zerocopy-derive |
| BSD-3-Clause | curve25519-dalek, ed25519-dalek, subtle, x25519-dalek |
| BSD-3-Clause OR Apache-2.0 | moxcms, pxfm |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | constant_time_eq, dunce |
| CDLA-Permissive-2.0 | webpki-root-certs, webpki-roots |
| ISC | libloading, rustls-webpki, untrusted |
| ISC AND (Apache-2.0 OR ISC) | aws-lc-rs |
| ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | aws-lc-sys |
| MIT | async-tungstenite, atoi, axum, axum-core, bech32, bytes, cfg_aliases, cookie-factory, data-encoding, dotenvy, generic-array, http-body, http-body-util, http-range-header, hyper, hyper-util, i18n-config, i18n-embed, i18n-embed-fl, i18n-embed-impl, instant-clip-tokenizer, lettre, libredox, libsqlite3-sys, matchers, mime_guess, mio, multer, nix, nom, nu-ansi-term, pem, quick-xml, realfft, redox_syscall, rust-embed, rust-embed-impl, rust-embed-utils, schannel, sharded-slab, simd-adler32, slab, spin, strsim, synstructure, tokio, tokio-macros, tokio-stream, tokio-tungstenite, tokio-util, tower, tower-http, tower-layer, tower-service, tracing, tracing-attributes, tracing-core, tracing-log, tracing-serde, tracing-subscriber, try-lock, valuable, want, winnow, zip, zmij |
| MIT AND BSD-3-Clause | matchit |
| MIT OR Apache-2.0 | adler32furious, aead, age, age-core, ahash, allocator-api2, android_system_properties, anstream, anstyle, anstyle-parse, anstyle-query, anstyle-wincon, arc-swap, argon2, asn1-rs, asn1-rs-derive, asn1-rs-impl, async-trait, base64, basic-toml, bitflags, blake2, block-buffer, borsh, bumpalo, cc, cfg-if, chacha20, cipher, clap, clap_builder, clap_derive, clap_lex, cmake, colorchoice, core-foundation, core-foundation-sys, core_detect, cpubits, cpufeatures, crc, crc-catalog, crc32fast, crossbeam-queue, crossbeam-utils, crypto-common, curve25519-dalek-derive, der-parser, deranged, digest, displaydoc, either, email-encoding, email_address, errno, etcetera, fdeflate, ff, filetime, find-msvc-tools, fixedbitset, flate2, form_urlencoded, futures, futures-channel, futures-core, futures-executor, futures-intrusive, futures-io, futures-macro, futures-sink, futures-task, futures-util, getrandom, group, hashbrown, hashlink, heck, hex, hkdf, hmac, hpke, http, httparse, httpdate, hybrid-array, idna, image, inout, io_tee, ipnet, is_terminal_polyfill, itoa, jni, jni-macros, jni-sys, jni-sys-macros, jobserver, js-sys, lazy_static, libc, lock_api, log, matrixmultiply, md-5, memmap2, mime, minimal-lexical, ndarray, num-bigint, num-complex, num-conv, num-integer, num-traits, oid-registry, once_cell, once_cell_polyfill, openssl-probe, ort, ort-sys, parking_lot, parking_lot_core, password-hash, pbkdf2, percent-encoding, pkg-config, png, powerfmt, ppv-lite86, primal-check, proc-macro-crate, proc-macro-error-attr3, proc-macro-error3, proc-macro2, proptest, quick-error, quinn, quinn-proto, quinn-udp, quote, rand, rand_chacha, rand_core, rand_pcg, rand_xorshift, rawpointer, rcgen, regex, regex-automata, regex-syntax, reqwest, rustc_version, rustfft, rusticata-macros, rustls-pki-types, rustls-platform-verifier, rustls-platform-verifier-android, rustversion, rusty-fork, salsa20, scopeguard, scrypt, security-framework, security-framework-sys, semver, serde, serde_core, serde_derive, serde_json, serde_path_to_error, serde_spanned, serde_urlencoded, sha1, sha2, sha3, shake, shlex, signal-hook-registry, simdutf8, sirocco, smallvec, socket2, sponge-cursor, sqlx, sqlx-core, sqlx-macros, sqlx-macros-core, sqlx-mysql, sqlx-postgres, sqlx-sqlite, stable_deref_trait, strength_reduce, stringprep, syn, tar, tempfile, thiserror, thiserror-impl, thread_local, time, time-core, time-macros, tokio-rustls, toml, toml_datetime, toml_edit, toml_parser, toml_writer, transpose, tungstenite, turboshake, type-map, typed-path, typenum, unarray, unic-langid, unic-langid-impl, unicase, unicode-bidi, universal-hash, url, utoipa, utoipa-gen, vcpkg, version_check, wait-timeout, wasm-bindgen, wasm-bindgen-futures, wasm-bindgen-macro, wasm-bindgen-macro-support, wasm-bindgen-shared, wasm-streams, web-sys, web-time, windows-link, windows-sys, windows-targets, windows_aarch64_gnullvm, windows_aarch64_msvc, windows_i686_gnu, windows_i686_gnullvm, windows_i686_msvc, windows_x86_64_gnu, windows_x86_64_gnullvm, windows_x86_64_msvc, x509-parser, yasna |
| MIT OR Apache-2.0 OR BSD-1-Clause | fiat-crypto |
| MIT OR Apache-2.0 OR LGPL-2.1-or-later | r-efi |
| MIT OR Apache-2.0 OR Zlib | lru-slab, zune-core, zune-jpeg |
| MIT OR Zlib OR Apache-2.0 | miniz_oxide |
| Unicode-3.0 | icu_collections, icu_locale_core, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, litemap, potential_utf, tinystr, writeable, yoke, yoke-derive, zerofrom, zerofrom-derive, zerotrie, zerovec, zerovec-derive |
| Unlicense OR MIT | aho-corasick, byteorder, byteorder-lite, jiff, jiff-core, jiff-static, jiff-tzdb, memchr, same-file, walkdir, winapi-util |
| Zlib | foldhash, zlib-rs |
| Zlib OR Apache-2.0 OR MIT | bytemuck, objc2-core-foundation, objc2-system-configuration, tinyvec |

## npm packages (`web/package-lock.json`)

| Licence | Packages |
| --- | --- |
| (MIT AND CC-BY-3.0) | spdx-ranges |
| (MIT OR CC0-1.0) | type-fest |
| 0BSD | tslib |
| Apache-2.0 | @eslint/config-array, @eslint/config-helpers, @eslint/core, @eslint/object-schema, @eslint/plugin-kit, @humanfs/core, @humanfs/node, @humanfs/types, @humanwhocodes/module-importer, @humanwhocodes/retry, @playwright/test, @stryker-mutator/api, @stryker-mutator/core, @stryker-mutator/instrumenter, @stryker-mutator/util, @stryker-mutator/vitest-runner, aria-query, axobject-query, baseline-browser-mapping, detect-libc, diff-match-patch, eslint-visitor-keys, expect-type, human-signals, mutation-server-protocol, mutation-testing-elements, mutation-testing-metrics, mutation-testing-report-schema, playwright, playwright-core, rxjs, spdx-correct, typed-inject, typescript, validate-npm-package-license, weapon-regex, xml-name-validator, yaml-ast-parser |
| BSD-2-Clause | damerau-levenshtein, entities, eslint-scope, espree, esrecurse, estraverse, esutils, normalize-package-data, uri-js, webidl-conversions |
| BSD-3-Clause | esquery, fast-uri, license-checker-rseidelsohn, qs, source-map, source-map-js, tough-cookie |
| BlueOak-1.0.0 | @isaacs/nonrecursive-glob-match, graceful-fs, jackspeak, lru-cache, minimatch, minipass, package-json-from-dist, path-scurry |
| CC-BY-3.0 | spdx-exceptions |
| CC-BY-4.0 | caniuse-lite |
| CC0-1.0 | language-subtag-registry, mdn-data, spdx-license-ids |
| ISC | @isaacs/cliui, @npmcli/fs, abbrev, cli-width, electron-to-chromium, flatted, foreground-child, glob, glob-parent, hosted-git-info, inherits, isexe, lru-cache, minimalistic-assert, minimatch, mute-stream, nopt, npm-normalize-package-bin, picocolors, read-installed-packages, read-package-json, saxes, semver, signal-exit, slide, which, yallist, yargs-parser |
| MIT | @acemir/cssom, @adobe/css-tools, @asamuzakjp/css-color, @asamuzakjp/dom-selector, @asamuzakjp/nwsapi, @babel/code-frame, @babel/compat-data, @babel/core, @babel/generator, @babel/helper-annotate-as-pure, @babel/helper-compilation-targets, @babel/helper-create-class-features-plugin, @babel/helper-globals, @babel/helper-member-expression-to-functions, @babel/helper-module-imports, @babel/helper-module-transforms, @babel/helper-optimise-call-expression, @babel/helper-plugin-utils, @babel/helper-replace-supers, @babel/helper-skip-transparent-expression-wrappers, @babel/helper-string-parser, @babel/helper-validator-identifier, @babel/helper-validator-option, @babel/helpers, @babel/parser, @babel/plugin-proposal-decorators, @babel/plugin-syntax-decorators, @babel/plugin-syntax-jsx, @babel/plugin-syntax-typescript, @babel/plugin-transform-destructuring, @babel/plugin-transform-explicit-resource-management, @babel/plugin-transform-modules-commonjs, @babel/plugin-transform-typescript, @babel/preset-typescript, @babel/runtime, @babel/template, @babel/traverse, @babel/types, @bcoe/v8-coverage, @csstools/css-calc, @csstools/css-color-parser, @csstools/css-parser-algorithms, @csstools/css-tokenizer, @eslint-community/eslint-utils, @eslint-community/regexpp, @eslint/eslintrc, @eslint/js, @exodus/bytes, @inquirer/ansi, @inquirer/checkbox, @inquirer/confirm, @inquirer/core, @inquirer/editor, @inquirer/expand, @inquirer/external-editor, @inquirer/figures, @inquirer/input, @inquirer/number, @inquirer/password, @inquirer/prompts, @inquirer/rawlist, @inquirer/search, @inquirer/select, @inquirer/type, @jridgewell/gen-mapping, @jridgewell/remapping, @jridgewell/resolve-uri, @jridgewell/sourcemap-codec, @jridgewell/trace-mapping, @noble/curves, @noble/hashes, @oxc-project/types, @pkgjs/parseargs, @redocly/ajv, @redocly/config, @redocly/openapi-core, @rolldown/binding-android-arm-eabi, @rolldown/binding-android-arm64, @rolldown/binding-darwin-arm64, @rolldown/binding-darwin-x64, @rolldown/binding-freebsd-x64, @rolldown/binding-linux-arm-gnueabihf, @rolldown/binding-linux-arm64-gnu, @rolldown/binding-linux-arm64-musl, @rolldown/binding-linux-ppc64-gnu, @rolldown/binding-linux-s390x-gnu, @rolldown/binding-linux-x64-gnu, @rolldown/binding-linux-x64-musl, @rolldown/binding-openharmony-arm64, @rolldown/binding-wasm32-wasi, @rolldown/binding-win32-arm64-msvc, @rolldown/binding-win32-x64-msvc, @rolldown/pluginutils, @sec-ant/readable-stream, @sindresorhus/merge-streams, @testing-library/dom, @testing-library/jest-dom, @testing-library/react, @testing-library/user-event, @types/aria-query, @types/chai, @types/deep-eql, @types/estree, @types/json-schema, @types/node, @types/react, @types/react-dom, @typescript-eslint/eslint-plugin, @typescript-eslint/parser, @typescript-eslint/project-service, @typescript-eslint/scope-manager, @typescript-eslint/tsconfig-utils, @typescript-eslint/type-utils, @typescript-eslint/types, @typescript-eslint/typescript-estree, @typescript-eslint/utils, @typescript-eslint/visitor-keys, @vitejs/plugin-react, @vitest/coverage-v8, @vitest/istanbul-lib-coverage, @vitest/istanbul-lib-report, @vitest/mocker, @vitest/spy, acorn, acorn-jsx, agent-base, ajv, angular-html-parser, ansi-colors, ansi-regex, ansi-styles, array-buffer-byte-length, array-find-index, array-includes, array.prototype.flat, array.prototype.flatmap, arraybuffer.prototype.slice, assertion-error, ast-types-flow, ast-v8-to-istanbul, async-function, async-generator-function, available-typed-arrays, balanced-match, bidi-js, brace-expansion, browserslist, call-bind, call-bind-apply-helpers, call-bound, callsites, chai, chalk, change-case, chardet, color-convert, color-name, colorette, commander, concat-map, convert-source-map, cookie, cross-spawn, css-tree, css.escape, cssstyle, csstype, data-urls, data-view-buffer, data-view-byte-length, data-view-byte-offset, debug, decimal.js, deep-is, define-data-property, define-properties, dequal, des.js, dom-accessibility-api, dunder-proto, eastasianwidth, emoji-regex, es-abstract, es-abstract-get, es-define-property, es-errors, es-module-lexer, es-object-atoms, es-set-tostringtag, es-shim-unscopables, es-to-primitive, escalade, escape-string-regexp, eslint, eslint-plugin-jsx-a11y, estree-walker, execa, fast-deep-equal, fast-json-stable-stringify, fast-levenshtein, fast-string-truncated-width, fast-string-width, fast-wrap-ansi, fdir, fflate, figures, file-entry-cache, find-up, flat-cache, for-each, fsevents, function-bind, function.prototype.name, functions-have-names, generator-function, gensync, get-intrinsic, get-proto, get-stream, get-symbol-description, globals, globalthis, gopd, has-bigints, has-flag, has-property-descriptors, has-proto, has-symbols, has-tostringtag, hasown, html-encoding-sniffer, http-proxy-agent, https-proxy-agent, iconv-lite, ignore, import-fresh, imurmurhash, indent-string, index-to-position, internal-slot, is-array-buffer, is-async-function, is-bigint, is-boolean-object, is-callable, is-core-module, is-data-view, is-date-object, is-document.all, is-extglob, is-finalizationregistry, is-fullwidth-code-point, is-generator-function, is-glob, is-map, is-negative-zero, is-number-object, is-plain-obj, is-potential-custom-element-name, is-regex, is-set, is-shared-array-buffer, is-stream, is-string, is-symbol, is-typed-array, is-unicode-supported, is-weakmap, is-weakref, is-weakset, isarray, js-levenshtein, js-md4, js-tokens, js-yaml, jsdom, jsesc, json-buffer, json-parse-even-better-errors, json-rpc-2.0, json-schema-traverse, json-stable-stringify-without-jsonify, json5, jsx-ast-utils, keyv, language-tags, levn, locate-path, lodash.clonedeep, lodash.groupby, lodash.merge, lz-string, magic-string, magicast, math-intrinsics, min-indent, mkdirp, ms, nanoid, napi-windows-process-start-time, natural-compare, node-releases, npm-run-path, object-inspect, object-keys, object.assign, object.fromentries, object.values, obug, openapi-typescript, optionator, own-keys, p-limit, p-locate, parent-module, parse-json, parse-ms, parse5, path-exists, path-key, picomatch, pluralize, possible-typed-array-names, postcss, prelude-ls, prettier, pretty-format, pretty-ms, progress, punycode, react, react-dom, react-is, react-router, redent, reflect.getprototypeof, regexp.prototype.flags, require-from-string, resolve-from, rolldown, safe-array-concat, safe-push-apply, safe-regex-test, safer-buffer, scheduler, set-cookie-parser, set-function-length, set-function-name, set-proto, shebang-command, shebang-regex, side-channel, side-channel-list, side-channel-map, side-channel-weakmap, spdx-compare, spdx-expression-parse, spdx-satisfies, std-env, stop-iteration-iterator, string-width, string.prototype.includes, string.prototype.trim, string.prototype.trimend, string.prototype.trimstart, strip-ansi, strip-final-newline, strip-indent, strip-json-comments, supports-color, symbol-tree, tinybench, tinyexec, tinyglobby, tinyrainbow, tldts, tldts-core, tr46, tree-kill, treeify, ts-api-utils, tunnel, type-check, typed-array-buffer, typed-array-byte-length, typed-array-byte-offset, typed-array-length, typed-rest-client, typescript-eslint, unbox-primitive, underscore, undici-types, unicorn-magic, update-browserslist-db, uri-js-replace, vite, vitest, w3c-xmlserializer, whatwg-mimetype, whatwg-url, which-boxed-primitive, which-builtin-type, which-collection, which-typed-array, why-is-node-running, word-wrap, wrap-ansi, ws, xmlchars, yocto-queue, yoctocolors, zod |
| MIT-0 | @csstools/color-helpers, @csstools/css-syntax-patches-for-csstree |
| MPL-2.0 | axe-core, lightningcss, lightningcss-android-arm64, lightningcss-darwin-arm64, lightningcss-darwin-x64, lightningcss-freebsd-x64, lightningcss-linux-arm-gnueabihf, lightningcss-linux-arm64-gnu, lightningcss-linux-arm64-musl, lightningcss-linux-x64-gnu, lightningcss-linux-x64-musl, lightningcss-win32-arm64-msvc, lightningcss-win32-x64-msvc |
| Python-2.0 | argparse |

## Python packages (`worker/uv.lock`)

This lock file includes the optional extra `train`. A default install does not have it.

| Licence | Packages |
| --- | --- |
| AGPL-3.0-only | ultralytics-platform |
| AGPL-3.0-or-later | ultralytics, ultralytics-thop |
| Apache-2.0 | accelerate, aiosignal, cachecontrol, coverage, cuda-bindings, cuda-pathfinder, cyclonedx-python-lib, faster-coco-eval, flatbuffers, frozenlist, hf-xet, huggingface-hub, kernels, license-expression, lightning-utilities, ml-dtypes, msgpack, multidict, onnx, opencv-python, opencv-python-headless, peft, pip-api, pip-audit, propcache, py-serializable, pyarrow, pydeprecate, pytorch-lightning, requests, requests-toolbelt, rfdetr, roboflow, safetensors, sortedcontainers, tokenizers, torch-hungarian, torchmetrics, transformers, tzdata, yarl |
| Apache-2.0 AND Apache-2.0 WITH LLVM-exception AND BSD-2-Clause AND BSD-3-Clause AND BSL-1.0 AND ISC AND MIT AND Zlib | torch |
| Apache-2.0 AND CNRI-Python | regex |
| Apache-2.0 AND MIT | aiohttp |
| Apache-2.0 OR BSD-2-Clause | packaging |
| BSD-2-Clause | boolean-py, pycocotools, pygments, ultrafast-pycocotools |
| BSD-3-Clause | av, click, colorama, contourpy, cycler, fsspec, httpcore, httpcore2, httpx, httpx2-jsfetch, idna, jinja2, kiwisolver, markupsafe, mpmath, mutmut, networkx, nvidia-ml-py, prettytable, protobuf, psutil, python-dateutil, python-dotenv, scipy, setproctitle, sympy, torchvision |
| BSD-3-Clause AND 0BSD AND MIT AND CC0-1.0 | numpy |
| BSD-3-Clause AND MIT | httpx2 |
| ISC | shellingham |
| LicenseRef-Matplotlib (PSF-based) | matplotlib |
| LicenseRef-NVIDIA-Proprietary | cuda-toolkit, nvidia-cublas, nvidia-cuda-cccl, nvidia-cuda-cupti, nvidia-cuda-nvrtc, nvidia-cuda-runtime, nvidia-cudnn-cu13, nvidia-cufft, nvidia-cufile, nvidia-cusolver, nvidia-cusparse, nvidia-cusparselt-cu13, nvidia-nccl-cu13, nvidia-nvjitlink, nvidia-nvshmem-cu13, nvidia-nvtx |
| MIT | annotated-doc, annotated-types, anyio, ast-serialize, attrs, charset-normalizer, filelock, filetype, fonttools, h11, hotcoco, iniconfig, libcst, librt, linkify-it-py, markdown-it-py, mdit-py-plugins, mdurl, mypy, mypy-extensions, onnxruntime, onnxslim, packageurl-python, pillow-avif-plugin, pip, pip-licenses, pip-requirements-parser, platformdirs, pluggy, pydantic, pydantic-core, pyparsing, pytest, pytest-cov, pyyaml, pyyaml-ft, rich, ruff, setuptools, simplejpeg, six, supervision, textual, tomli, tomli-w, tomlkit, triton, truststore, typer, typing-inspection, urllib3, wcwidth |
| MIT OR Apache-2.0 | vernier |
| MIT-CMU | pillow |
| MPL-2.0 | certifi, pathspec |
| MPL-2.0 AND MIT | tqdm |
| PSF-2.0 | aiohappyeyeballs, defusedxml, typing-extensions |

`cuda-toolkit` states no licence and contains no program. The project does not distribute it or the NVIDIA packages; only the extra `train` installs them.

The wheels of `faster-coco-eval` and `torch-hungarian` state no licence. Both repositories have Apache-2.0.
