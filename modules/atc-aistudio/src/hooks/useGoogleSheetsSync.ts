// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
import { useCallback, useState } from 'react';
import { useGoogleWorkspace } from '../contexts/GoogleWorkspaceContext';

const sheetStorageKey = (uid: string) => `atc_metrics_sheet_id:${uid}`;

export function useGoogleSheetsSync() {
  const { accessToken, isAuthenticated, user } = useGoogleWorkspace();
  const [isSyncing, setIsSyncing] = useState(false);
  const [lastSyncTime, setLastSyncTime] = useState<Date | null>(null);
  const [syncHistory, setSyncHistory] = useState<{service: 'sheets', timestamp: string, status: 'success' | 'error', latency: number}[]>([]);
  const [syncProgress] = useState<{ drive?: number; sheets?: number; docs?: number; calendar?: number; }>({});
  const spreadsheetId = user ? localStorage.getItem(sheetStorageKey(user.uid)) : null;

  // Creating a destination is an explicit user action. No spreadsheet is created
  // merely because Google authentication completed.
  const connectMetricsSheet = useCallback(async () => {
    if (!isAuthenticated || !accessToken || !user) {
      throw new Error('Google authentication is required');
    }
    if (isSyncing) throw new Error('Sync already in progress');

    setIsSyncing(true);
    try {
      const response = await fetch('https://sheets.googleapis.com/v4/spreadsheets', {
        method: 'POST',
        headers: {
          Authorization: `Bearer ${accessToken}`,
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          properties: { title: 'ATC System Metrics (synthetic demo data)' },
          sheets: [{ properties: { title: 'Synthetic Demo Metrics' } }],
        }),
      });
      if (!response.ok) throw new Error(`Google Sheets create failed: ${response.status}`);
      const data = await response.json();
      if (typeof data.spreadsheetId !== 'string' || !data.spreadsheetId) {
        throw new Error('Google Sheets did not return a spreadsheet ID');
      }
      const newSheetId = data.spreadsheetId;
      const headerResponse = await fetch(
        `https://sheets.googleapis.com/v4/spreadsheets/${newSheetId}/values/A1:E1?valueInputOption=RAW`,
        {
          method: 'PUT',
          headers: {
            Authorization: `Bearer ${accessToken}`,
            'Content-Type': 'application/json',
          },
          body: JSON.stringify({
            values: [['Data classification: SYNTHETIC DEMO ONLY', 'CPU demo (%)', 'Memory demo (%)', 'Network in demo (KB)', 'Network out demo (KB)']],
          }),
        },
      );
      if (!headerResponse.ok) throw new Error(`Google Sheets header write failed: ${headerResponse.status}`);
      localStorage.setItem(sheetStorageKey(user.uid), newSheetId);
      window.dispatchEvent(new CustomEvent('ATC_SYSTEM_ALERT', {
        detail: 'Synthetic demo metrics destination connected by explicit user action.',
      }));
    } finally {
      setIsSyncing(false);
    }
  }, [accessToken, isAuthenticated, isSyncing, user]);

  // This is a manual demo-data operation. No timer or background write is installed.
  const forceSync = useCallback(async (service: string = 'sheets') => {
    if (service !== 'sheets') throw new Error('Only the Sheets demo destination is supported');
    if (!isAuthenticated || !accessToken || !user || !spreadsheetId) {
      throw new Error('Connect a Google Sheets demo destination first');
    }
    if (isSyncing) throw new Error('Sync already in progress');

    setIsSyncing(true);
    const startTime = Date.now();
    try {
      const timestamp = new Date().toISOString();
      const values = [[
        timestamp,
        Math.floor(Math.random() * 100),
        Math.floor(Math.random() * 100),
        Math.floor(Math.random() * 1000),
        Math.floor(Math.random() * 1000),
      ]];
      const response = await fetch(
        `https://sheets.googleapis.com/v4/spreadsheets/${spreadsheetId}/values/A1:append?valueInputOption=RAW`,
        {
          method: 'POST',
          headers: {
            Authorization: `Bearer ${accessToken}`,
            'Content-Type': 'application/json',
          },
          body: JSON.stringify({ values }),
        },
      );
      const latency = Date.now() - startTime;
      if (!response.ok) throw new Error(`Google Sheets append failed: ${response.status}`);
      setLastSyncTime(new Date());
      setSyncHistory(prev => [...prev, { service: 'sheets', timestamp, status: 'success', latency }].slice(-50));
      window.dispatchEvent(new CustomEvent('ATC_SYSTEM_ALERT', {
        detail: 'Synthetic demo row appended to Google Sheets by explicit user action.',
      }));
    } catch (error) {
      setSyncHistory(prev => [...prev, {
        service: 'sheets',
        timestamp: new Date().toISOString(),
        status: 'error',
        latency: Date.now() - startTime,
      }].slice(-50));
      throw error;
    } finally {
      setIsSyncing(false);
    }
  }, [accessToken, isAuthenticated, isSyncing, spreadsheetId, user]);

  const serviceSyncTimes = {
    drive: null,
    sheets: lastSyncTime,
    docs: null,
    calendar: null,
  };

  return {
    isSyncing,
    lastSyncTime,
    syncHistory,
    serviceSyncTimes,
    syncProgress,
    spreadsheetId,
    connectMetricsSheet,
    forceSync,
  };
}
