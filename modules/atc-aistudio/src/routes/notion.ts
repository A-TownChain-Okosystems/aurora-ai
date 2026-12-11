// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
import { Router, Response } from 'express';
import { randomBytes, createHash } from 'node:crypto';
import { sql, eq } from 'drizzle-orm';
import { requireAuth, AuthRequest } from '../middleware/auth.ts';
import { db } from '../db/index.ts';
import { users } from '../db/schema.ts';

const router = Router();
const STATE_TTL_MINUTES = 10;

const getAppOrigin = () => {
  const appUrl = process.env.APP_URL;
  if (!appUrl) throw new Error('APP_URL is required');
  return new URL(appUrl).origin;
};

const ensureOAuthStateTable = async () => {
  await db.execute(sql`
    CREATE TABLE IF NOT EXISTS notion_oauth_transactions (
      state_hash TEXT PRIMARY KEY,
      uid TEXT NOT NULL,
      expires_at TIMESTAMPTZ NOT NULL,
      created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
    )
  `);
};

router.get('/auth/url', requireAuth, async (req: AuthRequest, res: Response) => {
  const uid = req.user?.uid;
  const clientId = process.env.NOTION_CLIENT_ID;
  const clientSecret = process.env.NOTION_CLIENT_SECRET;
  if (!uid) return res.status(401).json({ error: 'Unauthorized' });
  if (!clientId || !clientSecret) {
    return res.status(500).json({ error: 'Notion configuration error' });
  }

  try {
    const redirectUri = `${getAppOrigin()}/api/notion/auth/callback`;
    await ensureOAuthStateTable();
    const state = randomBytes(32).toString('base64url');
    const stateHash = createHash('sha256').update(state).digest('hex');
    await db.execute(sql`
      INSERT INTO notion_oauth_transactions (state_hash, uid, expires_at)
      VALUES (${stateHash}, ${uid}, NOW() + INTERVAL '10 minutes')
    `);

    const authUrl = new URL('https://api.notion.com/v1/oauth/authorize');
    authUrl.searchParams.set('owner', 'user');
    authUrl.searchParams.set('client_id', clientId);
    authUrl.searchParams.set('redirect_uri', redirectUri);
    authUrl.searchParams.set('response_type', 'code');
    authUrl.searchParams.set('state', state);
    res.setHeader('Cache-Control', 'no-store');
    return res.json({ url: authUrl.toString() });
  } catch (error) {
    console.error('Failed to initiate Notion OAuth:', error);
    return res.status(500).json({ error: 'Unable to initiate Notion authorization' });
  }
});

router.get('/auth/callback', async (req, res: Response) => {
  const { code, state, error } = req.query;
  if (error) {
    console.warn('Notion OAuth aborted by provider:', String(error).slice(0, 200));
    return res.status(400).type('text/plain').send('Authentication failed');
  }
  if (typeof code !== 'string' || typeof state !== 'string' || state.length < 32 || state.length > 256) {
    return res.status(400).type('text/plain').send('Invalid authorization response');
  }

  const clientId = process.env.NOTION_CLIENT_ID;
  const clientSecret = process.env.NOTION_CLIENT_SECRET;
  if (!clientId || !clientSecret) {
    return res.status(500).type('text/plain').send('Notion configuration error');
  }

  try {
    const redirectUri = `${getAppOrigin()}/api/notion/auth/callback`;
    await ensureOAuthStateTable();
    const stateHash = createHash('sha256').update(state).digest('hex');

    // Atomic consume: a transaction can be used once, and only before expiry.
    const consumed = await db.execute(sql`
      DELETE FROM notion_oauth_transactions
      WHERE state_hash = ${stateHash} AND expires_at > NOW()
      RETURNING uid
    `);
    const uid = consumed.rows?.[0]?.uid;
    if (typeof uid !== 'string' || !uid) {
      return res.status(400).type('text/plain').send('Authorization state is invalid, expired, or already used');
    }

    const encoded = Buffer.from(`${clientId}:${clientSecret}`).toString('base64');
    const response = await global.fetch('https://api.notion.com/v1/oauth/token', {
      method: 'POST',
      headers: {
        Accept: 'application/json',
        'Content-Type': 'application/json',
        Authorization: `Basic ${encoded}`,
      },
      body: JSON.stringify({
        grant_type: 'authorization_code',
        code,
        redirect_uri: redirectUri,
      }),
    });
    const data = await response.json() as { access_token?: string; error?: string };
    if (!response.ok || typeof data.access_token !== 'string' || !data.access_token) {
      console.error('Notion token exchange failed:', response.status, data.error || 'unknown error');
      return res.status(502).type('text/plain').send('Notion authorization failed');
    }

    const existingUser = await db.select({ uid: users.uid }).from(users).where(eq(users.uid, uid)).limit(1);
    if (existingUser.length === 0) {
      return res.status(404).type('text/plain').send('User account not found');
    }
    await db.update(users).set({ notionAccessToken: data.access_token }).where(eq(users.uid, uid));

    const targetOrigin = JSON.stringify(getAppOrigin());
    res.setHeader('Cache-Control', 'no-store');
    res.setHeader('Content-Security-Policy', "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'");
    return res.type('html').send(`
      <!doctype html>
      <html><body>
        <script>
          if (window.opener) {
            window.opener.postMessage({ type: 'OAUTH_AUTH_SUCCESS' }, ${targetOrigin});
            window.close();
          } else {
            document.body.textContent = 'Authentication successful. You may close this window.';
          }
        </script>
        <p>Authentication successful. This window should close automatically.</p>
      </body></html>
    `);
  } catch (err) {
    console.error('Notion OAuth callback failed:', err);
    return res.status(500).type('text/plain').send('Authentication failed');
  }
});

router.get('/pages', requireAuth, async (req: AuthRequest, res: Response) => {
  const uid = req.user?.uid;
  if (!uid) return res.status(401).json({ error: 'Unauthorized' });

  const existingUser = await db.select().from(users).where(eq(users.uid, uid)).limit(1);
  const token = existingUser[0]?.notionAccessToken;
  if (!token) return res.status(400).json({ error: 'Notion not connected' });

  try {
    const response = await global.fetch('https://api.notion.com/v1/search', {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${token}`,
        'Notion-Version': '2022-06-28',
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        filter: { property: 'object', value: 'page' },
      }),
    });
    const data = await response.json() as { message?: string };
    if (!response.ok) {
      if (response.status === 401) {
        await db.update(users).set({ notionAccessToken: null }).where(eq(users.uid, uid));
      }
      return res.status(response.status === 401 ? 401 : 502).json({ error: 'Notion API request failed' });
    }
    return res.json(data);
  } catch (err) {
    console.error('Notion pages request failed:', err);
    return res.status(502).json({ error: 'Notion API request failed' });
  }
});

export default router;
