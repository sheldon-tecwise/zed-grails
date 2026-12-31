# Grails for Zed (`zed-grails`)

Apache Grails support for [Zed](https://zed.dev) — bundling **GSP (Groovy Server Pages)** syntax highlighting, injections, and editor ergonomics together with the **Grails Language Server** ([`vdassios/grails-language-server`](https://github.com/vdassios/grails-language-server)) for both Groovy and GSP files.

## Features

### Grails Language Server (Groovy & GSP)
- **Dependency Injection & Grails Artefacts** — Resolves untyped injected services (`def bookService` -> `BookService`), controller/service/domain/taglib traits, and AST-transformed members (`render`, `redirect`, `params`, `log`, `save`, `get`, etc.).
- **GORM** — Dynamic finders (`findBy*`, `findAllBy*`, `countBy*`), criteria & `where` blocks, `constraints`, and `mapping`.
- **Conventions** — Completion and go-to-definition for views, templates (`render template: '...'`), layouts, controllers, and actions.
- **GSP Intelligence** — Taglib completion, hover documentation, diagnostics, and controller-typed model variables inside `${...}` expressions.
- **Project-Native Compilation** — Uses your project's own Gradle build, Groovy version (2.5–6), and Grails version (Grails 4–8).
- **Auto-Download** — Automatically downloads `grails-language-server-all.jar` from GitHub Releases (with offline fallback to previously downloaded versions).

### GSP Syntax & Editor Ergonomics
- **HTML & Grails Taglibs** — Highlights standard HTML alongside namespaced Grails tags (`<g:if>`, `<g:each>`, `<g:link>`, `<asset:stylesheet>`, `<tmpl:...>`, etc.).
- **Groovy Code Injection** — Injects Groovy syntax highlighting inside `${...}`, `<% ... %>`, `<%= ... %>`, `<%! ... %>`, and `#{...}`.
- **CSS & JavaScript Injection** — Highlights CSS in `<style>` blocks and JavaScript in `<script>`, `<asset:script>`, and `<g:javascript>` blocks.
- **Directives, Comments & Outline** — Supports `<%@ page ... %>` directives, `<%-- ... --%>` block comments (toggle-comment shortcuts), tag/bracket matching, auto-indentation, and Outline support for directives and elements with `id` attributes.

## Prerequisites

1. **Java (JDK)** matching your Grails project's Gradle build:
   - Grails 4: JDK 11–15
   - Grails 5–6: JDK 11–21 (depending on Groovy 3.0.x patch)
   - Grails 7–8: JDK 17–25
2. **Groovy extension** installed in Zed (from `zed: extensions`) for Groovy syntax highlighting and Groovy injections inside GSP files.
3. **Rust via `rustup`** (only needed when installing locally via *Install Dev Extension*).

> **Note:** If you previously installed the standalone `zed-gsp` extension, uninstall it first so two extensions do not claim `*.gsp` / `"GSP"` at the same time.

## Installing in Zed (Dev Extension)

1. Open Zed and run `zed: extensions` from the Command Palette (`Ctrl+Shift+P` / `Cmd+Shift+P`).
2. Click **Install Dev Extension**.
3. Select this directory (`/home/sheldon/Dev/grails/zed-grails`).

## Recommended Zed Configuration

### 1. Disable Zed's generic Groovy LSP for Grails projects

Zed's built-in Groovy extension registers a language server with ID `"groovy"` (generic `groovy-language-server`), which does not understand Grails DI or GORM and will show duplicate/false diagnostics.

Add this to your project's `.zed/settings.json` (recommended per-project) or your global `~/.config/zed/settings.json`:

```json
{
  "languages": {
    "Groovy": {
      "language_servers": ["grails-language-server", "!groovy", "..."]
    },
    "GSP": {
      "language_servers": ["grails-language-server", "..."]
    }
  }
}
```

### 2. Optional LSP Settings (JDK override, heap size, local JAR, Gradle timeout)

```json
{
  "lsp": {
    "grails-language-server": {
      "settings": {
        "java": {
          "home": "~/.sdkman/candidates/java/21.0.11-tem"
        },
        "jvmArgs": ["-Xmx2g"],
        "jarPath": "/optional/path/to/local/grails-language-server-all.jar"
      },
      "initialization_options": {
        "trusted": true,
        "gradle": {
          "timeoutSeconds": 300
        }
      }
    }
  }
}
```

- **`settings.java.home`** (or `javaHome`): Overrides the JDK used to run the server and Gradle (also sets `JAVA_HOME`). Useful when different Grails projects need different JDKs (e.g. JDK 17/21 for Grails 6 vs JDK 25 for Grails 8).
- **`settings.jvmArgs`**: Extra JVM flags passed before `-jar` (e.g. `["-Xmx2g"]` for large multi-module apps).
- **`settings.jarPath`**: Optional override to use a locally built `grails-language-server-all.jar` instead of auto-downloading from GitHub Releases.
- **`initialization_options.trusted`**: Defaults to `true` (Zed already enforces Worktree Trust before running workspace language servers). Set to `false` to explicitly disable Gradle execution.

### 3. Open the Gradle root

Make sure you open your Grails project at its **Gradle root** (the folder containing `gradlew` / `settings.gradle`), not a parent directory containing multiple projects.

## License

MIT — see [LICENSE](LICENSE).
