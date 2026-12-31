# Grails for Zed (`zed-grails`)

All-in-one Apache Grails support for [Zed](https://zed.dev) — **Groovy** and **GSP (Groovy Server Pages)** syntax highlighting plus the **Grails Language Server** ([`vdassios/grails-language-server`](https://github.com/vdassios/grails-language-server)) in a single zero-config extension.

## Quick Start

1. Make sure `java` is installed and matches your Grails project's Gradle build (JDK 11–15 for Grails 4, JDK 11–21 for Grails 5–6, JDK 17–25 for Grails 7–8).
2. In Zed, open **`zed: extensions`**, search for **Grails**, and click **Install**.
   *(If you previously installed the archived **Groovy** extension or standalone **GSP** extension, uninstall them so there are no duplicate grammar/LSP conflicts.)*
3. Open your Grails project at its **Gradle root** (the folder containing `gradlew` / `settings.gradle`).

No `settings.json` changes are required — `zed-grails` automatically downloads `grails-language-server-all.jar` (checking for updates at most once every 24 hours, with offline fallback) and attaches it to both `.groovy` and `.gsp` files.

## Features

### Grails Language Server (Groovy & GSP)
- **Dependency Injection & Grails Artefacts** — Resolves untyped injected services (`def bookService` → `BookService`), controller/service/domain/taglib traits, and AST-transformed members (`render`, `redirect`, `params`, `log`, `save`, `get`, etc.).
- **GORM** — Dynamic finders (`findBy*`, `findAllBy*`, `countBy*`), criteria & `where` blocks, `constraints`, and `mapping`.
- **Conventions** — Completion and go-to-definition for views, templates (`render template: '...'`), layouts, controllers, and actions.
- **GSP Intelligence** — Taglib completion, hover documentation, diagnostics, and controller-typed model variables inside `${...}` expressions.
- **Project-Native Compilation** — Compiles with your project's own Gradle build, Groovy version (2.5–6), and Grails version (Grails 4–8).

### Groovy & GSP Syntax Highlighting
- **Groovy & Gradle** — Full Tree-sitter syntax highlighting (`tree-sitter-groovy`), bracket matching, indentation, comments, and outline for `.groovy`, `.gradle`, and `Jenkinsfile`.
- **GSP (Groovy Server Pages)** — HTML + namespaced Grails taglibs (`<g:if>`, `<g:each>`, `<asset:stylesheet>`, `<tmpl:...>`, etc.), Groovy injections inside `${...}` / `<% ... %>` / `#{...}`, CSS/JS injections in `<style>`, `<script>`, `<asset:script>`, and `<g:javascript>`, `<%-- ... --%>` comments, and outline support.

## Optional Configuration

Everything works out of the box, but you can customize JDK selection, heap size, or a local JAR per project in `.zed/settings.json` (or globally in `~/.config/zed/settings.json`):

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

- **`settings.java.home`** (or `javaHome`): Overrides the JDK used to run the server and Gradle (also sets `JAVA_HOME`). Helpful when switching between Grails 6 (JDK 17/21) and Grails 8 (JDK 25) projects.
- **`settings.jvmArgs`**: Extra JVM flags passed before `-jar` (e.g. `["-Xmx2g"]` for large multi-module apps).
- **`settings.jarPath`**: Optional override to use a locally built `grails-language-server-all.jar` instead of auto-downloading from GitHub Releases.
- **`initialization_options.trusted`**: Defaults to `true` (Zed already enforces Worktree Trust before running workspace language servers). Set to `false` to disable Gradle execution.

## Installing Locally (Development)

> Only needed if you are hacking on the extension itself; requires Rust installed via [rustup](https://rustup.rs).

1. Clone this repository.
2. Open Zed → **`zed: extensions`** → **Install Dev Extension** → select the cloned directory.

## Credits

- Powered by [`vdassios/grails-language-server`](https://github.com/vdassios/grails-language-server) (Apache-2.0).
- Groovy Tree-sitter grammar by [`murtaza64/tree-sitter-groovy`](https://github.com/murtaza64/tree-sitter-groovy); Groovy language queries adapted from [`valentinegb/zed-groovy`](https://github.com/valentinegb/zed-groovy).
- GSP Tree-sitter grammar by [`tartarughina/tree-sitter-jsp`](https://github.com/tartarughina/tree-sitter-jsp).

## License

MIT — see [LICENSE](LICENSE).
