# bionic-reader: Project Plan

## Overview

A Rust CLI that transforms Markdown files into standalone HTML with bionic reading enhancements and an integrated RSVP (Rapid Serial Visual Presentation) reader.

```
input.md → parse → bionic transform → generate HTML → input_br.html
```

---

## Feature Specification

### Bionic Text Formatting

**Bold Fixation Points**
- Bold the leading portion of each word to create visual anchors
- Ratio is user-configurable (default: 0.4 or 40%)
- Algorithm: `bold_chars = max(1, floor(word_length * ratio))`

**Acronym Styling**
- Style detected acronyms with light purple (`#9370DB` or similar)
- Fallback detection: regex `[A-Z]{2,}` with basic filtering
- Enhanced detection (Ollama): context-aware identification
- Acronym expansion tooltips (Ollama): hover to see full form

**Exclusions**
- Code blocks (fenced and indented)
- Inline code spans
- URLs and link destinations
- HTML tags within markdown

### RSVP Overlay

**Trigger**
- Small icon/button rendered near the start of each paragraph
- Click opens the RSVP modal for that paragraph's content

**Display Model**
```
┌───────────────────────────────────────────────────────┐
│                                                       │
│        [prev]      [CURRENT]      [next]              │
│         dim        emphasized       dim               │
│                                                       │
│              ◀ ▐▐  ■  ▶  [300 ▼ WPM]                  │
│                                                       │
└───────────────────────────────────────────────────────┘
```

- Width: ~37.5% of viewport (3/8), horizontally centered
- Three-word viewport: previous word (faded), current word (bold/large), next word (faded)
- Words slide through; user's eyes remain fixed on center position

**Controls**
- Play / Pause toggle
- Reset (return to beginning of paragraph)
- Speed adjustment (WPM slider or dropdown)
- Default: 500 WPM

**Animation Requirements**
- Smooth transitions (CSS transitions or requestAnimationFrame)
- No jank or stutter
- Configurable easing

**Enhanced Chunking (Ollama)**
- Keep semantic phrases together (e.g., "New York" as single unit)
- Fallback: naive word-by-word tokenization

### Output

- Single self-contained `.html` file per input
- All CSS and JS embedded inline
- No external dependencies
- Output path: `{input_dir}/{filename}_br.html`

### Configuration

**File**: `.bionic-reader.toml` in the working directory

**Auto-creation**: If config doesn't exist, create with commented defaults on first run

```toml
# bionic-reader configuration
# Uncomment and modify values to override defaults

# Ratio of word to bold (0.0 - 1.0)
# bold_ratio = 0.4

# Default RSVP speed in words per minute
# wpm = 500

# Enable Ollama integration for enhanced features
# ollama_enabled = false

# Ollama API endpoint
# ollama_endpoint = "http://localhost:11434"

# Ollama model to use
# ollama_model = "mistral"
```

### CLI Interface

```
bionic-reader <file1.md> [file2.md] [file3.md] ...
```

**Behavior**
- Positional arguments only (no flags)
- Silent on success
- Print errors to stderr and exit immediately on first failure
- Exit code: 0 on success, 1 on error

---

## Architecture

### Module Structure

```
bionic-reader/
├── Cargo.toml
├── src/
│   ├── main.rs              # Entry point, CLI arg handling
│   ├── config.rs            # Config file parsing and defaults
│   ├── parser.rs            # Markdown parsing and AST traversal
│   ├── transform.rs         # Bionic formatting logic
│   │   ├── bold.rs          # Fixation point calculation
│   │   └── acronym.rs       # Acronym detection and styling
│   ├── ollama/
│   │   ├── mod.rs           # Ollama client and feature detection
│   │   ├── acronyms.rs      # AI-powered acronym detection + expansion
│   │   └── chunking.rs      # Semantic phrase chunking for RSVP
│   ├── html/
│   │   ├── mod.rs           # HTML generation orchestration
│   │   ├── renderer.rs      # AST to HTML conversion
│   │   ├── styles.rs        # Embedded CSS (const string)
│   │   └── scripts.rs       # Embedded JS for RSVP (const string)
│   └── error.rs             # Error types and handling
└── tests/
    ├── fixtures/            # Sample markdown files
    └── integration.rs       # End-to-end tests
```

### Data Flow

```
┌─────────────┐
│  main.rs    │  Parse args, load config, iterate files
└──────┬──────┘
       │
       ▼
┌─────────────┐
│ config.rs   │  Load or create .bionic-reader.toml
└──────┬──────┘
       │
       ▼
┌─────────────┐
│ parser.rs   │  Markdown → AST (pulldown-cmark events)
└──────┬──────┘
       │
       ▼
┌─────────────┐
│transform.rs │  Apply bionic formatting to text nodes
│             │  ├── bold.rs: calculate fixation points
│             │  └── acronym.rs: detect and style acronyms
└──────┬──────┘
       │
       ├──────────────────┐ (if ollama_enabled)
       │                  ▼
       │          ┌─────────────┐
       │          │ ollama/     │  Enhance acronym detection,
       │          │             │  get expansions, chunk phrases
       │          └──────┬──────┘
       │                 │
       ◀─────────────────┘
       │
       ▼
┌─────────────┐
│  html/      │  Generate standalone HTML
│  renderer   │  Embed CSS + JS
└──────┬──────┘
       │
       ▼
┌─────────────┐
│ Write file  │  {name}_br.html
└─────────────┘
```

---

## Dependencies

```toml
[package]
name = "bionic-reader"
version = "0.1.0"
edition = "2021"

[dependencies]
# Markdown parsing
pulldown-cmark = "0.10"

# Config file
toml = "0.8"
serde = { version = "1.0", features = ["derive"] }

# HTTP client for Ollama
reqwest = { version = "0.11", features = ["json", "blocking"] }

# JSON handling
serde_json = "1.0"

# HTML escaping
html-escape = "0.2"

# Error handling
thiserror = "1.0"
```

---

## Implementation Phases

### Phase 1: Foundation

**Goal**: Minimal working pipeline without Ollama

**Tasks**:
1. Project scaffolding and Cargo.toml setup
2. Implement `config.rs`
   - Define `Config` struct with serde
   - Load from `.bionic-reader.toml` if exists
   - Auto-create with commented defaults if missing
   - Merge file config with hardcoded defaults
3. Implement `parser.rs`
   - Wrap pulldown-cmark
   - Expose iterator over events
   - Track parser state (in code block, etc.)
4. Implement `transform/bold.rs`
   - `fn boldify(word: &str, ratio: f32) -> (String, String)` → (bold_part, rest)
5. Implement `transform/acronym.rs`
   - Regex-based detection
   - Filter false positives (single letters, common words)
6. Implement `html/renderer.rs`
   - Convert transformed AST to HTML string
   - Handle all markdown elements appropriately
7. Implement `main.rs`
   - Arg parsing (just collect positional args)
   - File I/O
   - Error handling with early exit

**Deliverable**: CLI that produces `_br.html` files with bolded fixation points and purple acronyms (no RSVP yet)

### Phase 2: RSVP Core

**Goal**: Functional RSVP overlay with basic word-by-word display

**Tasks**:
1. Design RSVP button markup
   - Small SVG icon
   - Positioned at paragraph start
   - `data-paragraph-id` attribute for targeting
2. Implement `html/styles.rs`
   - RSVP modal styles
   - Three-word display layout (flexbox)
   - Animation classes
   - Button and control styles
3. Implement `html/scripts.rs`
   - RSVP controller class
   - Word tokenization (naive split on whitespace)
   - Timing logic based on WPM
   - Play/pause/reset state machine
   - Keyboard shortcuts (space for play/pause, r for reset)
4. Integrate into renderer
   - Inject button into paragraph HTML
   - Embed styles and scripts into HTML template
5. Speed control UI
   - Dropdown or slider
   - Persist selection during session

**Deliverable**: Clickable RSVP buttons on paragraphs, functional modal with smooth word display

### Phase 3: RSVP Polish

**Goal**: Smooth animations and refined UX

**Tasks**:
1. Implement three-word viewport
   - Previous word (opacity 0.3, smaller font)
   - Current word (opacity 1.0, larger font, bold)
   - Next word (opacity 0.3, smaller font)
   - Slide animation between states
2. CSS transitions
   - Word position transitions
   - Opacity fades
   - Test on various browsers
3. Edge cases
   - Paragraph start (no previous word)
   - Paragraph end (no next word)
   - Single-word paragraphs
   - Empty paragraphs (hide button)
4. Accessibility
   - Focus management
   - Escape to close modal
   - ARIA labels

**Deliverable**: Polished, smooth RSVP experience

### Phase 4: Ollama Integration

**Goal**: Enhanced acronym detection and semantic chunking

**Tasks**:
1. Implement `ollama/mod.rs`
   - HTTP client setup
   - Health check / availability detection
   - Graceful fallback if unavailable
2. Implement `ollama/acronyms.rs`
   - Prompt engineering for acronym extraction
   - Parse response into structured data
   - Cache results per document
   - Expansion lookup for tooltips
3. Implement `ollama/chunking.rs`
   - Prompt for semantic phrase boundaries
   - Parse into chunk list
   - Integrate with RSVP word list
4. Integrate tooltips
   - Add `title` attribute or custom tooltip div
   - Style tooltip on hover
5. Update transform pipeline
   - Check `ollama_enabled` in config
   - Call Ollama services when available
   - Fall back to regex/naive methods otherwise

**Deliverable**: AI-enhanced acronym tooltips and smarter RSVP phrasing when Ollama is available

### Phase 5: Hardening

**Goal**: Production-ready reliability

**Tasks**:
1. Comprehensive error messages
   - File not found
   - Parse errors with line numbers
   - Ollama connection failures
   - Invalid config values
2. Edge case testing
   - Empty files
   - Files with only code blocks
   - Deeply nested markdown
   - Unicode and emoji handling
   - Very long words
   - Very long paragraphs
3. Performance testing
   - Large files
   - Many files
   - Ollama timeout handling
4. Documentation
   - README with usage examples
   - Config file documentation
   - Troubleshooting guide

**Deliverable**: Robust, well-documented tool

---

## Technical Details

### Bionic Bold Algorithm

```rust
fn calculate_bold_length(word_len: usize, ratio: f32) -> usize {
    if word_len == 0 {
        return 0;
    }
    let bold = (word_len as f32 * ratio).floor() as usize;
    bold.max(1).min(word_len)
}

fn boldify(word: &str, ratio: f32) -> (String, String) {
    let chars: Vec<char> = word.chars().collect();
    let bold_len = calculate_bold_length(chars.len(), ratio);
    let bold_part: String = chars[..bold_len].iter().collect();
    let rest: String = chars[bold_len..].iter().collect();
    (bold_part, rest)
}
```

### Acronym Detection (Fallback)

```rust
use regex::Regex;

fn detect_acronyms(text: &str) -> Vec<&str> {
    let re = Regex::new(r"\b[A-Z]{2,}\b").unwrap();
    re.find_iter(text)
        .map(|m| m.as_str())
        .filter(|s| !is_common_word(s))
        .collect()
}

fn is_common_word(s: &str) -> bool {
    // Filter out things that look like acronyms but aren't
    matches!(s, "I" | "A" | "OK" | "AM" | "PM")
}
```

### Ollama Prompt Templates

**Acronym Detection + Expansion**:
```
Analyze the following text and identify all acronyms. For each acronym, provide its expansion if known.

Text:
{paragraph_text}

Respond in JSON format only:
{
  "acronyms": [
    {"acronym": "API", "expansion": "Application Programming Interface"},
    {"acronym": "NASA", "expansion": "National Aeronautics and Space Administration"}
  ]
}

If an acronym's expansion is unknown, use null for the expansion value.
```

**Semantic Chunking**:
```
Split the following text into semantic chunks for rapid serial visual presentation. Keep meaningful phrases together (e.g., proper nouns, common expressions). Each chunk should be 1-3 words.

Text:
{paragraph_text}

Respond in JSON format only:
{
  "chunks": ["The quick", "brown fox", "jumps over", "the lazy", "dog"]
}
```

### HTML Template Structure

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title}</title>
  <style>
    {embedded_css}
  </style>
</head>
<body>
  <article class="bionic-content">
    {rendered_content}
  </article>
  
  <div id="rsvp-modal" class="rsvp-modal hidden">
    <div class="rsvp-container">
      <div class="rsvp-display">
        <span class="rsvp-prev"></span>
        <span class="rsvp-current"></span>
        <span class="rsvp-next"></span>
      </div>
      <div class="rsvp-controls">
        <button class="rsvp-btn" data-action="reset">↺</button>
        <button class="rsvp-btn" data-action="play">▶</button>
        <select class="rsvp-speed">
          <option value="200">200 WPM</option>
          <option value="300">300 WPM</option>
          <option value="400">400 WPM</option>
          <option value="500" selected>500 WPM</option>
          <option value="600">600 WPM</option>
          <option value="700">700 WPM</option>
          <option value="800">800 WPM</option>
        </select>
        <button class="rsvp-btn" data-action="close">✕</button>
      </div>
    </div>
  </div>
  
  <script>
    {embedded_js}
  </script>
</body>
</html>
```

### CSS Sketch

```css
/* Bionic text */
.bionic-bold {
  font-weight: 700;
}

.bionic-acronym {
  color: #9370DB;
  cursor: help;
}

.bionic-acronym[title] {
  border-bottom: 1px dotted #9370DB;
}

/* RSVP trigger */
.rsvp-trigger {
  display: inline-block;
  width: 18px;
  height: 18px;
  margin-right: 8px;
  cursor: pointer;
  opacity: 0.5;
  transition: opacity 0.2s;
  vertical-align: middle;
}

.rsvp-trigger:hover {
  opacity: 1;
}

/* RSVP modal */
.rsvp-modal {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.8);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 9999;
}

.rsvp-modal.hidden {
  display: none;
}

.rsvp-container {
  width: 37.5%;
  min-width: 300px;
  background: #1a1a1a;
  border-radius: 12px;
  padding: 40px 20px 20px;
}

.rsvp-display {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 20px;
  font-family: system-ui, sans-serif;
  margin-bottom: 30px;
}

.rsvp-prev,
.rsvp-next {
  font-size: 1.2rem;
  color: rgba(255, 255, 255, 0.3);
  min-width: 80px;
  text-align: center;
}

.rsvp-prev { text-align: right; }
.rsvp-next { text-align: left; }

.rsvp-current {
  font-size: 2.5rem;
  font-weight: 700;
  color: #fff;
  min-width: 150px;
  text-align: center;
}

.rsvp-controls {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
}

.rsvp-btn {
  background: #333;
  border: none;
  color: #fff;
  padding: 8px 16px;
  border-radius: 6px;
  cursor: pointer;
  font-size: 1rem;
}

.rsvp-btn:hover {
  background: #444;
}

.rsvp-speed {
  background: #333;
  border: none;
  color: #fff;
  padding: 8px 12px;
  border-radius: 6px;
  cursor: pointer;
}
```

### JavaScript Sketch

```javascript
class RSVPReader {
  constructor() {
    this.modal = document.getElementById('rsvp-modal');
    this.prevEl = this.modal.querySelector('.rsvp-prev');
    this.currentEl = this.modal.querySelector('.rsvp-current');
    this.nextEl = this.modal.querySelector('.rsvp-next');
    this.speedSelect = this.modal.querySelector('.rsvp-speed');
    
    this.words = [];
    this.index = 0;
    this.playing = false;
    this.intervalId = null;
    
    this.bindEvents();
  }
  
  bindEvents() {
    document.querySelectorAll('.rsvp-trigger').forEach(btn => {
      btn.addEventListener('click', (e) => this.open(e.target.dataset.paragraphId));
    });
    
    this.modal.querySelector('[data-action="play"]').addEventListener('click', () => this.toggle());
    this.modal.querySelector('[data-action="reset"]').addEventListener('click', () => this.reset());
    this.modal.querySelector('[data-action="close"]').addEventListener('click', () => this.close());
    this.speedSelect.addEventListener('change', () => this.updateSpeed());
    
    document.addEventListener('keydown', (e) => {
      if (!this.modal.classList.contains('hidden')) {
        if (e.code === 'Space') { e.preventDefault(); this.toggle(); }
        if (e.code === 'KeyR') { this.reset(); }
        if (e.code === 'Escape') { this.close(); }
      }
    });
  }
  
  open(paragraphId) {
    const p = document.querySelector(`[data-paragraph-id="${paragraphId}"]`);
    this.words = this.tokenize(p.textContent);
    this.index = 0;
    this.render();
    this.modal.classList.remove('hidden');
  }
  
  close() {
    this.pause();
    this.modal.classList.add('hidden');
  }
  
  tokenize(text) {
    // Basic whitespace split; Ollama chunking replaces this
    return text.split(/\s+/).filter(w => w.length > 0);
  }
  
  get wpm() {
    return parseInt(this.speedSelect.value, 10);
  }
  
  get interval() {
    return 60000 / this.wpm;
  }
  
  render() {
    this.prevEl.textContent = this.words[this.index - 1] || '';
    this.currentEl.textContent = this.words[this.index] || '';
    this.nextEl.textContent = this.words[this.index + 1] || '';
  }
  
  play() {
    if (this.playing) return;
    this.playing = true;
    this.updatePlayButton();
    this.intervalId = setInterval(() => this.advance(), this.interval);
  }
  
  pause() {
    this.playing = false;
    this.updatePlayButton();
    clearInterval(this.intervalId);
  }
  
  toggle() {
    this.playing ? this.pause() : this.play();
  }
  
  reset() {
    this.pause();
    this.index = 0;
    this.render();
  }
  
  advance() {
    if (this.index >= this.words.length - 1) {
      this.pause();
      return;
    }
    this.index++;
    this.render();
  }
  
  updateSpeed() {
    if (this.playing) {
      this.pause();
      this.play();
    }
  }
  
  updatePlayButton() {
    const btn = this.modal.querySelector('[data-action="play"]');
    btn.textContent = this.playing ? '⏸' : '▶';
  }
}

document.addEventListener('DOMContentLoaded', () => new RSVPReader());
```

---

## Testing Strategy

### Unit Tests

- `config.rs`: Default values, file parsing, merge logic
- `transform/bold.rs`: Various word lengths and ratios
- `transform/acronym.rs`: Detection edge cases
- `html/renderer.rs`: Correct HTML escaping, structure

### Integration Tests

- End-to-end file processing
- Config file creation
- Ollama fallback behavior (mock unavailable server)

### Manual Testing

- Visual inspection of output HTML
- RSVP smoothness across browsers
- Tooltip display
- Keyboard navigation

---

## Open Questions / Future Considerations

Items explicitly out of scope but worth noting:

1. **Dark/light mode**: Currently assumes dark RSVP modal; could add theme detection
2. **Mobile responsiveness**: RSVP modal sizing on small screens
3. **Internationalization**: Word boundaries differ by language
4. **Custom CSS injection**: Let users provide additional styles
5. **Watch mode**: Auto-rebuild on file changes
6. **Batch parallelism**: Process multiple files concurrently (currently sequential + fail-fast)

---

## Success Criteria

The project is complete when:

1. `bionic-reader file.md` produces `file_br.html` with correct bionic formatting
2. Clicking an RSVP button opens a smooth, functional three-word reader
3. Speed adjustment works without glitches
4. Config file is auto-created with documented defaults
5. Ollama integration enhances acronym tooltips and chunking when available
6. The tool fails fast with clear error messages
7. Output HTML is fully self-contained and renders correctly in modern browsers
