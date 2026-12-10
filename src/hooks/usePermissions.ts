import { invoke } from '@tauri-apps/api/core';
import { useState, useEffect } from 'react';

export function usePermissions() {
  const [hasAccessibility, setHasAccessibility] = useState(false);
  const [checking, setChecking] = useState(false);

  const check = async () => {
    setChecking(true);
    try {
      const result: boolean = await invoke('check_accessibility_permission');
      setHasAccessibility(result);
    } catch {
      setHasAccessibility(false);
    } finally {
      setChecking(false);
    }
  };

  const openAccessibilitySettings = async () => {
    await invoke('open_accessibility_settings');
  };

  useEffect(() => {
    check();
  }, []);

  return { hasAccessibility, checking, check, openAccessibilitySettings };
}
