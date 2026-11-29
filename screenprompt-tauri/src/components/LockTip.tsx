// MIT License - Copyright (c) 2026 ScreenPrompt Contributors

import '../styles/LockTip.css';
import { mod } from '../utils/platform';

/**
 * One-time explanation of locked mode, shown over the notes the first time the
 * user locks the overlay (see `lockTipShown` in the config). It can't be clicked
 * while locked, so App hides it on a timer or when the overlay unlocks.
 */
function LockTip({ keysOnly = false }: { keysOnly?: boolean }) {
  return (
    <div className="lock-tip" role="status">
      <strong>Locked: clicks go through to the app below.</strong>
      <span>Scrolling works on the app behind too. {mod()}+scroll here moves your notes.</span>
      {keysOnly ? (
        // macOS without the Accessibility permission: only the lock shortcut gets out
        <span>Unlock: press {mod()}+Shift+L. Allow ScreenPrompt under Accessibility in System Settings for Esc and {mod()}+click.</span>
      ) : (
        <span>Unlock: press Esc, or {mod()}+click the lock icon.</span>
      )}
    </div>
  );
}

export default LockTip;
