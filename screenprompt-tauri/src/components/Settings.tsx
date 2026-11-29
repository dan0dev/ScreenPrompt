// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-shell';
import type { Config } from '../types';
import { TEXT_COLORS, BG_COLORS, FONT_FAMILIES, fontLabel } from '../types';
import { linesPerMinute, MAX_SCROLL_SPEED, MIN_SCROLL_SPEED } from '../utils/autoScroll';
import { STORIES_URL, showNotice } from '../utils/whatsNew';
import ShortcutsPanel from './ShortcutsPanel';
import '../styles/Settings.css';
import { IS_MAC } from '../utils/platform';

interface SettingsProps {
  config: Config;
  setConfig: (updates: Partial<Config>) => Promise<void>;
  onClose: () => void;
  appVersion: string;
  updateAvailable: boolean;
  updateVersion: string;
  onUpdateInstall: () => void;
  // Resolved keyboard layout, for the shortcut list
  layout: string;
}

function Settings({ config, setConfig, onClose, appVersion, updateAvailable, updateVersion, onUpdateInstall, layout }: SettingsProps) {
  const [showShortcuts, setShowShortcuts] = useState(false);
  // macOS (experimental): whether the window still asks to be left out of capture
  const [captureStatus, setCaptureStatus] = useState<string | null>(null);
  useEffect(() => {
    if (!IS_MAC) return;
    invoke<string>('capture_exclusion_status')
      .then(setCaptureStatus)
      .catch((e: unknown) => console.error('Failed to read capture status:', e));
  }, []);
  const [opacity, setOpacity] = useState(config.opacity);
  const [fontFamily, setFontFamily] = useState(config.fontFamily);
  const [fontSize, setFontSize] = useState(config.fontSize);
  const [fontColor, setFontColor] = useState(config.fontColor);
  const [bgColor, setBgColor] = useState(config.bgColor);
  const [autoCheckUpdates, setAutoCheckUpdates] = useState(config.autoCheckUpdates);
  const [markdown, setMarkdown] = useState(config.markdown);
  const [scrollSpeed, setScrollSpeed] = useState(config.scrollSpeed);
  const [keyboardLayout, setKeyboardLayout] = useState(config.keyboardLayout);

  const handleOpacityChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const value = parseFloat(e.target.value);
    setOpacity(value);
    setConfig({ opacity: value }); // Real-time preview
  };

  const handleFontFamilyChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
    const value = e.target.value;
    setFontFamily(value);
  };

  const handleFontSizeChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const value = parseInt(e.target.value, 10);
    if (value >= 8 && value <= 48) {
      setFontSize(value);
    }
  };

  const handleTextColorClick = (color: string) => {
    setFontColor(color);
  };

  const handleBgColorClick = (color: string) => {
    setBgColor(color);
  };

  const handleAutoCheckUpdatesChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setAutoCheckUpdates(e.target.checked);
  };

  const handleSave = async () => {
    await setConfig({
      opacity,
      fontFamily,
      fontSize,
      fontColor,
      bgColor,
      autoCheckUpdates,
      keyboardLayout,
      markdown,
      scrollSpeed,
    });
    onClose();
  };

  const handleCancel = async () => {
    // Restore original opacity
    await setConfig({ opacity: config.opacity });
    onClose();
  };

  const handleDocsClick = async () => {
    await open('https://github.com/dan0dev/ScreenPrompt');
  };

  const handleShowNotice = async () => {
    try {
      const noticeText = await invoke<string>('show_ethical_notice');
      await showNotice(noticeText);
    } catch (error) {
      console.error('Failed to show notice:', error);
    }
  };

  // The shortcut list replaces the page while open; this component stays mounted,
  // so unsaved changes are still here when it closes
  if (showShortcuts) {
    return <ShortcutsPanel layout={layout} onClose={() => setShowShortcuts(false)} />;
  }

  const layouts = [
    { value: 'auto', label: 'Auto' },
    { value: 'en', label: 'English' },
    { value: 'hu', label: 'Hungarian' },
  ];

  return (
    <div className="settings">
      <div className="settings-header">
        <h2>Settings</h2>
        <button className="close-button" onClick={handleCancel} title="Close settings" aria-label="Close settings">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round">
            <path d="M18 6 6 18M6 6l12 12" />
          </svg>
        </button>
      </div>

      <div className="settings-content">
        {/* One quiet line: Settings is opened on purpose, so this is seen without popping up anywhere */}
        <button className="story-banner" onClick={() => open(STORIES_URL)}>
          <span>How do you use ScreenPrompt?</span>
          <span className="story-banner-link">Share your story →</span>
        </button>

        {/* Appearance */}
        <section className="settings-section">
          <span className="section-title">Appearance</span>
          <div className="section-card">
            <div className="control-field">
              <div className="field-row">
                <span className="field-label">Opacity</span>
                <span className="field-value">{Math.round(opacity * 100)}%</span>
              </div>
              <input
                id="opacity"
                type="range"
                min="0.1"
                max="1"
                step="0.05"
                value={opacity}
                onChange={handleOpacityChange}
                className="opacity-slider"
              />
            </div>

            <div className="control-field">
              <label className="field-label" htmlFor="font-family">Font</label>
              <select id="font-family" value={fontFamily} onChange={handleFontFamilyChange} className="select-input">
                {FONT_FAMILIES.map((family) => (
                  <option key={family} value={family}>
                    {fontLabel(family)}
                  </option>
                ))}
              </select>
            </div>

            <div className="control-field">
              <label className="field-label" htmlFor="font-size">Size</label>
              <div className="field-inline">
                <input
                  id="font-size"
                  type="number"
                  min="8"
                  max="48"
                  value={fontSize}
                  onChange={handleFontSizeChange}
                  className="number-input"
                />
                <span className="field-suffix">px</span>
              </div>
            </div>
          </div>
        </section>

        {/* Colors */}
        <section className="settings-section">
          <span className="section-title">Colors</span>
          <div className="section-card">
            <div className="control-field">
              <span className="field-label">Text</span>
              <div className="swatch-row">
                <span className="swatch-preview" style={{ backgroundColor: fontColor }} />
                <div className="swatch-grid">
                  {TEXT_COLORS.map((color) => (
                    <button
                      key={color}
                      className={`swatch${fontColor.toUpperCase() === color.toUpperCase() ? ' selected' : ''}`}
                      style={{ backgroundColor: color }}
                      onClick={() => handleTextColorClick(color)}
                      title={color}
                      aria-label={`Text color ${color}`}
                    />
                  ))}
                </div>
              </div>
            </div>

            <div className="control-field">
              <span className="field-label">Background</span>
              <div className="swatch-row">
                <span className="swatch-preview" style={{ backgroundColor: bgColor }} />
                <div className="swatch-grid">
                  {BG_COLORS.map((color) => (
                    <button
                      key={color}
                      className={`swatch${bgColor.toUpperCase() === color.toUpperCase() ? ' selected' : ''}`}
                      style={{ backgroundColor: color }}
                      onClick={() => handleBgColorClick(color)}
                      title={color}
                      aria-label={`Background color ${color}`}
                    />
                  ))}
                </div>
              </div>
            </div>
          </div>
        </section>

        {/* Behavior */}
        <section className="settings-section">
          <span className="section-title">Behavior</span>
          <div className="section-card">
            <label className="toggle" htmlFor="markdown">
              <span className="toggle-text">Format text (Markdown)</span>
              <input
                id="markdown"
                type="checkbox"
                checked={markdown}
                onChange={(e) => setMarkdown(e.target.checked)}
              />
              <span className="toggle-track" aria-hidden="true" />
            </label>

            <div className="control-field">
              <div className="field-row">
                <label className="field-label" htmlFor="scroll-speed">Auto-scroll speed</label>
                <span className="field-value">
                  {scrollSpeed} · {linesPerMinute(scrollSpeed)} lines/min
                </span>
              </div>
              <input
                id="scroll-speed"
                type="range"
                min={MIN_SCROLL_SPEED}
                max={MAX_SCROLL_SPEED}
                step="1"
                value={scrollSpeed}
                onChange={(e) => setScrollSpeed(parseInt(e.target.value, 10))}
                className="opacity-slider"
              />
            </div>

            {/* macOS (experimental) has no update download yet; position presets are
                Control+Option on every layout there */}
            {!IS_MAC && (
            <label className="toggle" htmlFor="auto-updates">
              <span className="toggle-text">Check for updates on startup</span>
              <input
                id="auto-updates"
                type="checkbox"
                checked={autoCheckUpdates}
                onChange={handleAutoCheckUpdatesChange}
              />
              <span className="toggle-track" aria-hidden="true" />
            </label>
            )}

            {!IS_MAC && (
            <div className="control-field">
              <span className="field-label">Keyboard layout</span>
              <div className="segmented" role="group" aria-label="Keyboard layout">
                {layouts.map((l) => (
                  <button
                    key={l.value}
                    className={`segment${keyboardLayout === l.value ? ' selected' : ''}`}
                    onClick={() => setKeyboardLayout(l.value)}
                    aria-pressed={keyboardLayout === l.value}
                  >
                    {l.label}
                  </button>
                ))}
              </div>
            </div>
            )}
          </div>
        </section>
      </div>

      <div className="settings-version-info">
        <span className="version-label">v{appVersion}</span>
        {IS_MAC ? (
          <span
            className="version-up-to-date"
            title="Tested on macOS 26.7.3 with Zoom, Google Meet in Chrome and Microsoft Teams. Other apps and macOS versions are untested."
          >
            macOS · experimental{captureStatus && ` · ${captureStatus === 'hidden' ? 'hidden from screen sharing' : `NOT hidden: ${captureStatus}`}`}
          </span>
        ) : updateAvailable ? (
          <button className="version-update-link" onClick={onUpdateInstall}>
            v{updateVersion} available — install now
          </button>
        ) : (
          <span className="version-up-to-date">Up to date</span>
        )}
      </div>

      <div className="settings-footer">
        <button className="link-button" onClick={handleDocsClick}>
          Docs &amp; Help
        </button>
        <button className="link-button" onClick={() => setShowShortcuts(true)}>
          Shortcuts
        </button>
        <button className="link-button" onClick={handleShowNotice}>
          Notice
        </button>
        <div className="footer-spacer" />
        <button className="button cancel-button" onClick={handleCancel}>
          Cancel
        </button>
        <button className="button save-button" onClick={handleSave}>
          Save
        </button>
      </div>
    </div>
  );
}

export default Settings;
