/// Embedded JavaScript for RSVP functionality.
pub const JS: &str = r#"
class RSVPReader {
  constructor() {
    this.modal = document.getElementById('rsvp-modal');
    this.display = this.modal.querySelector('.rsvp-display');
    this.prevEl = this.modal.querySelector('.rsvp-prev');
    this.currentEl = this.modal.querySelector('.rsvp-current');
    this.nextEl = this.modal.querySelector('.rsvp-next');
    this.speedSelect = this.modal.querySelector('.rsvp-speed');
    this.progressEl = this.modal.querySelector('.rsvp-progress');
    this.progressFill = this.modal.querySelector('.rsvp-progress-fill');
    this.playBtn = this.modal.querySelector('[data-action="play"]');
    this.resetBtn = this.modal.querySelector('[data-action="reset"]');
    this.closeBtn = this.modal.querySelector('[data-action="close"]');

    this.words = [];
    this.index = 0;
    this.playing = false;
    this.intervalId = null;
    this.animationFrame = null;
    this.lastTrigger = null;

    this.bindEvents();
    this.setupAccessibility();
  }

  bindEvents() {
    // RSVP trigger buttons
    document.querySelectorAll('.rsvp-trigger').forEach(btn => {
      btn.addEventListener('click', (e) => {
        e.preventDefault();
        const paragraphId = e.currentTarget.dataset.paragraphId;
        this.lastTrigger = e.currentTarget;
        this.open(paragraphId);
      });

      // Also handle Enter/Space on trigger buttons
      btn.addEventListener('keydown', (e) => {
        if (e.code === 'Enter' || e.code === 'Space') {
          e.preventDefault();
          const paragraphId = e.currentTarget.dataset.paragraphId;
          this.lastTrigger = e.currentTarget;
          this.open(paragraphId);
        }
      });
    });

    // Modal controls
    this.playBtn.addEventListener('click', () => this.toggle());
    this.resetBtn.addEventListener('click', () => this.reset());
    this.closeBtn.addEventListener('click', () => this.close());
    this.speedSelect.addEventListener('change', () => this.updateSpeed());

    // Click outside to close
    this.modal.addEventListener('click', (e) => {
      if (e.target === this.modal) {
        this.close();
      }
    });

    // Keyboard shortcuts (global)
    document.addEventListener('keydown', (e) => this.handleKeydown(e));
  }

  setupAccessibility() {
    // Trap focus within modal when open
    this.modal.addEventListener('keydown', (e) => {
      if (e.code !== 'Tab') return;

      const focusable = this.modal.querySelectorAll(
        'button:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])'
      );
      const first = focusable[0];
      const last = focusable[focusable.length - 1];

      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && document.activeElement === last) {
        e.preventDefault();
        first.focus();
      }
    });
  }

  handleKeydown(e) {
    // Ignore if modal is hidden
    if (!this.modal.classList.contains('visible')) return;

    // Ignore if typing in an input
    if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA') return;

    switch (e.code) {
      case 'Space':
        e.preventDefault();
        this.toggle();
        break;
      case 'KeyR':
        if (!e.metaKey && !e.ctrlKey) {
          e.preventDefault();
          this.reset();
        }
        break;
      case 'Escape':
        e.preventDefault();
        this.close();
        break;
      case 'ArrowLeft':
        e.preventDefault();
        this.stepBack();
        break;
      case 'ArrowRight':
        e.preventDefault();
        this.stepForward();
        break;
      case 'ArrowUp':
        e.preventDefault();
        this.increaseSpeed();
        break;
      case 'ArrowDown':
        e.preventDefault();
        this.decreaseSpeed();
        break;
      case 'Home':
        e.preventDefault();
        this.goToStart();
        break;
      case 'End':
        e.preventDefault();
        this.goToEnd();
        break;
    }
  }

  open(paragraphId) {
    const p = document.querySelector(`[data-paragraph-id="${paragraphId}"]`);
    if (!p) return;

    this.words = this.tokenize(p.textContent);
    if (this.words.length === 0) return;

    this.index = 0;
    this.updateDisplayState();
    this.render();

    // Show modal with animation
    this.modal.classList.remove('hidden');
    // Force reflow for animation
    void this.modal.offsetWidth;
    this.modal.classList.add('visible');

    // Focus the play button for keyboard navigation
    requestAnimationFrame(() => this.playBtn.focus());

    // Announce to screen readers
    this.currentEl.setAttribute('aria-live', 'polite');
  }

  close() {
    this.pause();

    // Hide with animation
    this.modal.classList.remove('visible');

    // Wait for animation to complete
    setTimeout(() => {
      this.modal.classList.add('hidden');
      // Return focus to trigger button
      if (this.lastTrigger) {
        this.lastTrigger.focus();
      }
    }, 200);
  }

  tokenize(text) {
    // Split on whitespace or pipe characters, filter empty entries
    return text.split(/\s+|\|/).filter(w => w.length > 0);
  }

  get wpm() {
    return parseInt(this.speedSelect.value, 10);
  }

  get interval() {
    return 60000 / this.wpm;
  }

  get progress() {
    if (this.words.length <= 1) return 100;
    return Math.round((this.index / (this.words.length - 1)) * 100);
  }

  updateDisplayState() {
    // Update CSS classes for edge cases
    this.display.classList.toggle('at-start', this.index === 0);
    this.display.classList.toggle('at-end', this.index >= this.words.length - 1);
    this.display.classList.toggle('single-word', this.words.length === 1);
    this.display.classList.toggle('completed', this.index >= this.words.length - 1 && !this.playing);
  }

  render() {
    // Trigger animation
    this.display.classList.add('animating');
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        this.display.classList.remove('animating');
      });
    });

    // Update words
    this.prevEl.textContent = this.words[this.index - 1] || '';
    this.currentEl.textContent = this.words[this.index] || '';
    this.nextEl.textContent = this.words[this.index + 1] || '';

    // Update progress
    if (this.progressEl) {
      this.progressEl.textContent = `${this.index + 1} / ${this.words.length}`;
    }

    if (this.progressFill) {
      this.progressFill.style.width = `${this.progress}%`;
    }

    this.updateDisplayState();
  }

  play() {
    if (this.playing) return;

    // If at end, restart
    if (this.index >= this.words.length - 1) {
      this.index = 0;
      this.render();
    }

    this.playing = true;
    this.updatePlayButton();

    // Use more precise timing
    const tick = () => {
      if (!this.playing) return;

      this.advance();

      if (this.index < this.words.length - 1) {
        this.intervalId = setTimeout(tick, this.interval);
      }
    };

    this.intervalId = setTimeout(tick, this.interval);
  }

  pause() {
    this.playing = false;
    this.updatePlayButton();
    if (this.intervalId) {
      clearTimeout(this.intervalId);
      this.intervalId = null;
    }
    this.updateDisplayState();
  }

  toggle() {
    this.playing ? this.pause() : this.play();
  }

  reset() {
    this.pause();
    this.index = 0;
    this.render();
    this.playBtn.focus();
  }

  advance() {
    if (this.index >= this.words.length - 1) {
      this.pause();
      return;
    }
    this.index++;
    this.render();
  }

  stepBack() {
    this.pause();
    if (this.index > 0) {
      this.index--;
      this.render();
    }
  }

  stepForward() {
    this.pause();
    if (this.index < this.words.length - 1) {
      this.index++;
      this.render();
    }
  }

  goToStart() {
    this.pause();
    this.index = 0;
    this.render();
  }

  goToEnd() {
    this.pause();
    this.index = this.words.length - 1;
    this.render();
  }

  increaseSpeed() {
    const options = Array.from(this.speedSelect.options);
    const currentIndex = options.findIndex(opt => opt.selected);
    if (currentIndex < options.length - 1) {
      this.speedSelect.selectedIndex = currentIndex + 1;
      this.updateSpeed();
    }
  }

  decreaseSpeed() {
    const options = Array.from(this.speedSelect.options);
    const currentIndex = options.findIndex(opt => opt.selected);
    if (currentIndex > 0) {
      this.speedSelect.selectedIndex = currentIndex - 1;
      this.updateSpeed();
    }
  }

  updateSpeed() {
    if (this.playing) {
      this.pause();
      this.play();
    }
  }

  updatePlayButton() {
    this.playBtn.textContent = this.playing ? '⏸' : '▶';
    this.playBtn.setAttribute('aria-label', this.playing ? 'Pause' : 'Play');
    this.playBtn.classList.toggle('playing', this.playing);
  }
}

// Initialize when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
  // Only initialize if there are RSVP triggers
  if (document.querySelector('.rsvp-trigger')) {
    new RSVPReader();
  }
});
"#;
