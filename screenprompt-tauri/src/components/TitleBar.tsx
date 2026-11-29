// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

import { getCurrentWindow } from '@tauri-apps/api/window';
import '../styles/TitleBar.css';
import { IS_MAC } from '../utils/platform';

const appWindow = getCurrentWindow();

interface TitleBarProps {
  onSettingsClick: () => void;
  checked?: boolean;
  updateAvailable?: boolean;
  updateVersion?: string;
  appVersion?: string;
  onUpdateClick?: () => void;
}

function TitleBar({ onSettingsClick, checked, updateAvailable, updateVersion, appVersion, onUpdateClick }: TitleBarProps) {
  const handleClose = async () => {
    await appWindow.close();
  };

  return (
    <div data-tauri-drag-region className="title-bar">
      <div data-tauri-drag-region className="title-left">
        {IS_MAC && (
          // macOS: the close button is a red "traffic light" dot on the left
          <button className="mac-close" onClick={handleClose} title="Close" aria-label="Close">
            <svg width="6" height="6" viewBox="0 0 6 6" aria-hidden="true">
              <path d="M1 1l4 4M5 1L1 5" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
            </svg>
          </button>
        )}
        <img src="/icon.png" alt="SP" className="title-icon" />
        <span data-tauri-drag-region className="title">ScreenPrompt</span>
        {appVersion && <span data-tauri-drag-region className="title-version">{appVersion}</span>}
        {IS_MAC && (
          <span
            data-tauri-drag-region
            className="dev-tag experimental-tag"
            title="macOS support is experimental: hiding from screen sharing was tested on macOS 26.7.3 with Zoom, Google Meet and Teams only"
          >
            EXPERIMENTAL
          </span>
        )}
        {__LOCAL_BUILD__ && (
          <span data-tauri-drag-region className="dev-tag" title="Built locally, not an official release">
            DEV
          </span>
        )}
      </div>
      <div className="title-bar-buttons">
        {updateAvailable ? (
          <button
            className="title-bar-button update-badge"
            onClick={onUpdateClick}
            title={`Install v${updateVersion}`}
          >
            <span className="update-long">New version available</span>
            <span className="update-short">Update</span>
          </button>
        ) : checked ? (
          <span className="version-badge" title={`v${appVersion} is the latest version`}>
            <span className="ok-dot" aria-hidden="true">✓</span>
            <span className="up-to-date-text">Up to date</span>
          </span>
        ) : null}
        <button className="title-bar-button settings" onClick={onSettingsClick} title="Settings" aria-label="Settings">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round">
            <circle cx="12" cy="12" r="3" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
          </svg>
        </button>
        {!IS_MAC && (
          <button className="title-bar-button close" onClick={handleClose} title="Close" aria-label="Close">
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round">
              <path d="M18 6 6 18M6 6l12 12" />
            </svg>
          </button>
        )}
      </div>
    </div>
  );
}

export default TitleBar;
