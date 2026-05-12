/// Embedded CSS for bionic reading and RSVP.
pub const CSS: &str = r#"
/* Base styles */
* {
  box-sizing: border-box;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.6;
  max-width: 800px;
  margin: 0 auto;
  padding: 20px;
  color: #e0e0e0;
  background: #1a1a1a;
}

/* Bionic text */
.bionic-bold {
  font-weight: 700;
}

.bionic-acronym {
  color: #B19CD9;
  cursor: help;
}

.bionic-acronym[title] {
  border-bottom: 1px dotted #B19CD9;
}

/* Content styles */
.bionic-content {
  position: relative;
}

.bionic-content h1,
.bionic-content h2,
.bionic-content h3,
.bionic-content h4,
.bionic-content h5,
.bionic-content h6 {
  margin-top: 1.5em;
  margin-bottom: 0.5em;
  line-height: 1.3;
}

.bionic-content p {
  margin: 1em 0;
  position: relative;
}

.bionic-content pre {
  background: #2d2d2d;
  padding: 1em;
  overflow-x: auto;
  border-radius: 4px;
  border: 1px solid #404040;
}

.bionic-content code {
  background: #2d2d2d;
  padding: 0.2em 0.4em;
  border-radius: 3px;
  font-family: "SF Mono", "Consolas", "Liberation Mono", Menlo, monospace;
  font-size: 0.9em;
  color: #e0e0e0;
}

.bionic-content pre code {
  background: none;
  padding: 0;
}

.bionic-content blockquote {
  border-left: 4px solid #505050;
  margin: 1em 0;
  padding-left: 1em;
  color: #a0a0a0;
}

.bionic-content ul,
.bionic-content ol {
  margin: 1em 0;
  padding-left: 2em;
}

.bionic-content li {
  margin: 0.5em 0;
}

.bionic-content a {
  color: #6db3f2;
  text-decoration: none;
}

.bionic-content a:hover {
  text-decoration: underline;
  color: #8ec5f5;
}

.bionic-content img {
  max-width: 100%;
  height: auto;
}

.bionic-content hr {
  border: none;
  border-top: 1px solid #404040;
  margin: 2em 0;
}

.bionic-content table {
  border-collapse: collapse;
  width: 100%;
  margin: 1em 0;
}

.bionic-content th,
.bionic-content td {
  border: 1px solid #404040;
  padding: 0.5em;
  text-align: left;
}

.bionic-content th {
  background: #2d2d2d;
}

/* RSVP trigger */
.rsvp-trigger {
  display: inline-block;
  width: 18px;
  height: 18px;
  margin-right: 8px;
  cursor: pointer;
  opacity: 0.4;
  transition: opacity 0.2s ease, transform 0.2s ease;
  vertical-align: middle;
  position: relative;
  top: -1px;
}

.rsvp-trigger:hover {
  opacity: 1;
  transform: scale(1.1);
}

.rsvp-trigger:focus {
  opacity: 1;
  outline: 2px solid #9370DB;
  outline-offset: 2px;
  border-radius: 2px;
}

.rsvp-trigger svg {
  width: 100%;
  height: 100%;
}

/* RSVP modal */
.rsvp-modal {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 9999;
  opacity: 0;
  visibility: hidden;
  transition: opacity 0.2s ease, background 0.2s ease, visibility 0.2s;
}

.rsvp-modal.visible {
  opacity: 1;
  visibility: visible;
  background: rgba(0, 0, 0, 0.85);
}

.rsvp-modal.hidden {
  display: none;
}

.rsvp-container {
  width: auto;
  min-width: 320px;
  max-width: 90%;
  background: #1a1a1a;
  border-radius: 12px;
  padding: 40px 30px 20px;
  box-shadow: 0 4px 30px rgba(0, 0, 0, 0.3);
  transform: scale(0.95);
  transition: transform 0.2s ease;
}

.rsvp-modal.visible .rsvp-container {
  transform: scale(1);
}

/* Three-word display */
.rsvp-display {
  display: flex;
  align-items: center;
  justify-content: center;
  font-family: system-ui, -apple-system, sans-serif;
  margin-bottom: 30px;
  min-height: 100px;
  position: relative;
  overflow: hidden;
}

.rsvp-word-container {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0;
  transition: transform 0.12s cubic-bezier(0.25, 0.1, 0.25, 1);
}

.rsvp-prev,
.rsvp-next {
  font-size: 1.1rem;
  color: rgba(255, 255, 255, 0.25);
  width: 100px;
  text-align: center;
  flex-shrink: 1;
  transition: all 0.12s cubic-bezier(0.25, 0.1, 0.25, 1);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.rsvp-prev {
  text-align: right;
  padding-right: 15px;
}

.rsvp-next {
  text-align: left;
  padding-left: 15px;
}

.rsvp-current {
  font-size: 2.8rem;
  font-weight: 700;
  color: #fff;
  min-width: 100px;
  text-align: center;
  flex-shrink: 0;
  transition: all 0.12s cubic-bezier(0.25, 0.1, 0.25, 1);
  white-space: nowrap;
}

/* Animation states */
.rsvp-display.animating .rsvp-current {
  transform: scale(1.02);
}

.rsvp-display.at-start .rsvp-prev {
  opacity: 0;
}

.rsvp-display.at-end .rsvp-next {
  opacity: 0;
}

.rsvp-display.single-word .rsvp-prev,
.rsvp-display.single-word .rsvp-next {
  opacity: 0;
}

/* Completion state */
.rsvp-display.completed .rsvp-current {
  color: #9370DB;
}

/* Progress bar */
.rsvp-progress-bar {
  width: 100%;
  height: 3px;
  background: #333;
  border-radius: 2px;
  margin-bottom: 20px;
  overflow: hidden;
}

.rsvp-progress-fill {
  height: 100%;
  background: linear-gradient(90deg, #9370DB, #B19CD9);
  border-radius: 2px;
  transition: width 0.12s ease-out;
  width: 0%;
}

/* Controls */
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
  padding: 12px 20px;
  border-radius: 8px;
  cursor: pointer;
  font-size: 1.1rem;
  transition: all 0.15s ease;
  min-width: 50px;
}

.rsvp-btn:hover {
  background: #444;
  transform: translateY(-1px);
}

.rsvp-btn:active {
  background: #555;
  transform: translateY(0);
}

.rsvp-btn:focus {
  outline: 2px solid #9370DB;
  outline-offset: 2px;
}

.rsvp-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
  transform: none;
}

.rsvp-btn.playing {
  background: #9370DB;
}

.rsvp-btn.playing:hover {
  background: #A580E0;
}

.rsvp-speed {
  background: #333;
  border: none;
  color: #fff;
  padding: 12px 14px;
  border-radius: 8px;
  cursor: pointer;
  font-size: 0.9rem;
  transition: background 0.15s ease;
}

.rsvp-speed:hover {
  background: #444;
}

.rsvp-speed:focus {
  outline: 2px solid #9370DB;
  outline-offset: 2px;
}

/* Progress text */
.rsvp-progress {
  display: flex;
  align-items: center;
  justify-content: center;
  margin-top: 15px;
  font-size: 0.85rem;
  color: rgba(255, 255, 255, 0.5);
  font-variant-numeric: tabular-nums;
}

/* Keyboard shortcuts hint */
.rsvp-hints {
  text-align: center;
  margin-top: 20px;
  font-size: 0.75rem;
  color: rgba(255, 255, 255, 0.3);
}

.rsvp-hints kbd {
  background: #333;
  padding: 2px 6px;
  border-radius: 3px;
  margin: 0 2px;
  font-family: inherit;
}

/* Responsive adjustments */
@media (max-width: 600px) {
  .rsvp-container {
    width: 90%;
    min-width: unset;
    padding: 30px 15px 15px;
  }

  .rsvp-current {
    font-size: 2rem;
    min-width: 150px;
  }

  .rsvp-prev,
  .rsvp-next {
    font-size: 0.9rem;
    width: 70px;
  }

  .rsvp-hints {
    display: none;
  }
}
"#;
