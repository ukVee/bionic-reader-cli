# Bionic Reader CLI

A Rust command-line tool that transforms Markdown files into standalone HTML with **Bionic Reading** enhancement and an interactive **RSVP (Rapid Serial Visual Presentation)** speed reader.

Bionic Reading improves reading speed and comprehension by bolding the leading portion of each word, guiding your eye through text more efficiently. The RSVP reader displays text one word at a time for rapid consumption.

## Table of Contents

- [Features](#features)
- [Installation](#installation)
- [Usage](#usage)
- [Configuration](#configuration)
- [How It Works](#how-it-works)
- [RSVP Reader](#rsvp-reader)
- [Examples](#examples)
- [Development](#development)
- [License](#license)

## Features

- **Bionic Reading Enhancement** - Bolds the leading portion of each word to guide the reader's eye
- **RSVP Speed Reader** - Interactive overlay displaying text word-by-word at configurable speeds (200-800 WPM)
- **Acronym Detection** - Automatically styles acronyms (e.g., API, NASA) with distinctive formatting
- **Self-Contained Output** - Generates single HTML files with all CSS and JavaScript embedded
- **Code-Aware** - Preserves code blocks and inline code without transformation
- **Dark Theme** - Clean, readable dark theme by default
- **Fully Accessible** - ARIA labels, keyboard navigation, and focus management

## Installation

### From Source

Requires [Rust](https://www.rust-lang.org/tools/install) 1.70 or later.

```bash
git clone https://github.com/yourusername/bionic-reader-cli.git
cd bionic-reader-cli
cargo build --release
```

The binary will be available at `target/release/bionic-reader`.

### Add to PATH (Optional)

```bash
# Copy to a directory in your PATH
cp target/release/bionic-reader ~/.local/bin/

# Or create a symlink
ln -s $(pwd)/target/release/bionic-reader ~/.local/bin/bionic-reader
```

## Usage

```bash
bionic-reader <file1.md> [file2.md] [file3.md] ...
```

For each input file, an HTML file is generated in the same directory with `_br.html` suffix:

```bash
bionic-reader document.md
# Creates: document_br.html

bionic-reader docs/chapter1.md docs/chapter2.md
# Creates: docs/chapter1_br.html, docs/chapter2_br.html
```

### Exit Codes

- `0` - Success
- `1` - Error (file not found, invalid markdown, etc.)

## Configuration

Configuration is stored in `.bionic-reader.toml` in your working directory. A default file with commented options is created on first run.

```toml
# Portion of each word to bold (0.0-1.0)
# Default: 0.4 (40% of each word)
bold_ratio = 0.4

# Default RSVP speed in words per minute
# Default: 500
wpm = 500

# Ollama AI integration (experimental, not yet implemented)
# ollama_enabled = false
# ollama_endpoint = "http://localhost:11434"
# ollama_model = "mistral"
```

### Configuration Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `bold_ratio` | float | `0.4` | Portion of each word to bold (0.0-1.0) |
| `wpm` | integer | `500` | Default RSVP speed in words per minute |

## How It Works

### Bionic Reading Algorithm

The tool calculates how many characters to bold using:

```
bold_chars = max(1, floor(word_length × bold_ratio))
```

For example, with the default ratio of 0.4:
- "Hello" (5 chars) → **He**llo (2 bold)
- "Reading" (7 chars) → **Rea**ding (2 bold)
- "I" (1 char) → **I** (1 bold)

### What Gets Transformed

| Content Type | Transformed? |
|-------------|--------------|
| Regular text | Yes |
| Headings | Yes |
| List items | Yes |
| Block quotes | Yes |
| Code blocks | No |
| Inline code | No |
| URLs | No |
| HTML tags | No |

### Acronym Detection

Words that are entirely uppercase with 2+ characters are detected as acronyms and styled with a light purple color and dotted underline. Common false positives (I, A, OK, AM, PM, etc.) are filtered out.

## RSVP Reader

Each paragraph in the generated HTML includes a small play button that opens the RSVP reader overlay.

### Controls

| Control | Action |
|---------|--------|
| Play/Pause button | Start or pause reading |
| Reset button | Return to first word |
| Speed dropdown | Select WPM (200-800) |
| Close button (×) | Exit RSVP mode |

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `Space` | Play/Pause |
| `R` | Reset to beginning |
| `←` | Previous word |
| `→` | Next word |
| `↑` | Increase speed |
| `↓` | Decrease speed |
| `Home` | Jump to start |
| `End` | Jump to end |
| `Esc` | Close RSVP reader |

### Display

The RSVP reader shows a three-word viewport:
- **Previous word** - Faded, smaller text
- **Current word** - Bold, large text with bionic styling
- **Next word** - Faded, smaller text

A progress bar and word counter show your position in the text.

## Examples

### Basic Usage

```bash
# Convert a single file
bionic-reader notes.md

# Convert multiple files
bionic-reader chapter1.md chapter2.md chapter3.md

# Open the result in your browser
bionic-reader article.md && firefox article_br.html
```

### Sample Input

```markdown
# Introduction to APIs

An API (Application Programming Interface) allows different
software systems to communicate. Modern REST APIs use HTTP
methods like GET, POST, PUT, and DELETE.

## Example Code

Here's a simple request:

```python
response = requests.get("https://api.example.com/data")
```
```

### Sample Output

The generated HTML will have:
- "Introduction" → **Intr**oduction
- "API" → styled as an acronym
- Code block preserved exactly as written
- RSVP trigger button at the start of each paragraph

## Development

### Building

```bash
cargo build           # Debug build
cargo build --release # Release build
```

### Running Tests

```bash
cargo test              # All tests
cargo test --lib        # Unit tests only
cargo test --test integration  # Integration tests only
```

### Project Structure

```
bionic-reader-cli/
├── Cargo.toml              # Dependencies and metadata
├── .bionic-reader.toml     # Configuration file
├── src/
│   ├── main.rs             # CLI entry point
│   ├── config.rs           # Configuration loading
│   ├── parser.rs           # Markdown parsing state
│   ├── error.rs            # Error types
│   ├── transform/
│   │   ├── mod.rs          # Module exports
│   │   ├── bold.rs         # Bionic bold algorithm
│   │   └── acronym.rs      # Acronym detection
│   └── html/
│       ├── mod.rs          # Module exports
│       ├── renderer.rs     # HTML generation
│       ├── styles.rs       # Embedded CSS
│       └── scripts.rs      # Embedded JavaScript (RSVP)
└── tests/
    ├── integration.rs      # End-to-end tests
    └── fixtures/           # Test markdown files
```

### Dependencies

| Crate | Purpose |
|-------|---------|
| `pulldown-cmark` | Markdown parsing |
| `serde` + `toml` | Configuration file handling |
| `html-escape` | XSS prevention |
| `thiserror` | Error type derivation |
| `regex` | Acronym pattern matching |
| `reqwest` | HTTP client (future Ollama integration) |

## License

[Add your license here]

---

**Tip:** For the best reading experience, view the generated HTML files in full-screen mode with your browser's reader view disabled.
