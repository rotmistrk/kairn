# Markdown: highlight fenced code as a fragment

Priority: low. Requested 2025-11-28.

## Request

In a Markdown file, the body of a fence like ```` ```java ```` is
highlighted with that language's rules, but as a fragment, not a whole
file. A Java method on its own, with a `...` placeholder, must look right
(no error-looking colors) even though it sits outside a class:

```java
int wordCount(String s) { ... }
```

## Where things stand

- Highlighting is syntect, in `txv-edit/src/highlight`, one syntax per
  file chosen by extension. syntect is lexical: it has no semantic
  errors, so the visible problem is a grammar that expects its usual
  surroundings (Java wants a class around a method, Go a `package`) and
  scopes the bare fragment oddly, and `...` is not valid code.
- The Markdown grammar can embed other languages inside fences; check
  that the syntax set we load includes it and the target languages.

## Plan

1. Find out what happens today for the common fences (java, rust, go,
   python, js/ts, c/cpp, sh, json, yaml, toml, sql, html). Add a sample
   Markdown document with one fence of each as a test fixture.
2. Fence info string -> syntax: accept `java`, `Java`, ```` ```java title="X" ````,
   `{.java}`, and aliases (`js`, `sh`, `yml`, `rs`).
3. Fragment mode: highlight each fence body on its own, with a per-language
   wrapper that is parsed but never shown (for example `class _ {` and `}`
   around Java members). A language without a wrapper entry is parsed as
   is. The wrapper table is data, not code: a Tcl setting
   (`md.fragment-wrap.java`) with built-in defaults.
4. Treat `...` and `…` as a placeholder: dim, never an error style.
5. A fence whose language is unknown stays plain.

## Tests

- Per language: a fence with a bare method / function / statement list.
  The tokens of the fragment get the same styles as in a complete file
  (compare with the same code inside its usual wrapper).
- `...` gets the placeholder style.
- An unclosed fence highlights to the end of the file and does not leak
  into the following text once closed.
- Editing inside a fence re-highlights only the fence.
- Fences inside lists and block quotes.
