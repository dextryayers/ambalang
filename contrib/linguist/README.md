# Linguist submission for Ambalang

GitHub detects languages through [github-linguist/linguist](https://github.com/github-linguist/linguist).
A repository cannot register a private language by itself, and
`.gitattributes` overrides only work for languages Linguist already knows.
To make `.amb` appear as **Ambalang** with a sea-blue color on GitHub, the
language must be accepted upstream.

## Status

- Extension: `.amb`
- Scope: `source.ambalang`
- Color: `#0B6E8A` (sea blue)
- Grammar: [`grammars/ambalang`](../../grammars/ambalang)
- Samples: [`samples/Ambalang`](samples/Ambalang), MIT licensed
- Upstream entry: [`Ambalang.yml`](Ambalang.yml)

Linguist currently requires substantial public usage before accepting a new
language. The exact thresholds are described in its contributing guide; as of
this writing, they are on the order of thousands of files for an extension
that appears many times per repository. A young language is usually rejected
until real-world usage grows. Do not manufacture repositories to game the
count.

## Steps

1. **Publish the grammar as its own repository.** Linguist's
   `script/add-grammar` expects a grammar repository URL. The source is in
   `grammars/ambalang`; split it into a repository such as
   `ambalang-tmLanguage` with a permitted license.
2. **Confirm public usage.** Use GitHub search, for example
   `extension:amb fork:false`, and record the result count and the
   distribution across `user/repo` combinations.
3. **Fork and clone Linguist.**

   ```sh
   git clone https://github.com/<you>/linguist.git
   cd linguist
   script/bootstrap
   ```

4. **Add the language entry** to `lib/linguist/languages.yml`, using
   `Ambalang.yml` from this directory. Omit `language_id` for now.
5. **Register the grammar.**

   ```sh
   script/add-grammar https://github.com/<you>/ambalang-tmLanguage
   ```

6. **Add samples** from `samples/Ambalang` to `samples/Ambalang/` in the
   Linguist checkout. Samples must be real code, small, and clearly licensed.
7. **Generate the language ID.**

   ```sh
   script/update-ids
   ```

8. **Run the tests.**

   ```sh
   bundle exec rake test
   ```

9. **Open a pull request** using the Linguist template. Include:
   - the GitHub search result link for `.amb`,
   - the grammar repository,
   - the sample license (MIT for these samples),
   - a short description of the language.

10. **Wait for release and deployment.** After a Linguist release reaches
    GitHub, language statistics update on the next repository processing.

## What is already done in this repository

- A TextMate grammar with the `source.ambalang` scope.
- A ready-to-paste `languages.yml` entry with the sea-blue color.
- Representative, MIT-licensed `.amb` samples.
- Tooling tests that keep the grammar, entry, and samples present and
  consistent.

The remaining steps require publishing the grammar and an upstream pull
request, which cannot be completed from inside this repository alone.
