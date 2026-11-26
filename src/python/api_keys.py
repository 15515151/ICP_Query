import hashlib
import secrets
import sqlite3
import time
import uuid
from contextlib import closing
from pathlib import Path

SCHEMA = Path(__file__).with_name('api_keys.sql').read_text(encoding='utf-8')
DAILY_MIGRATION = Path(__file__).with_name('api_keys_daily.sql').read_text(encoding='utf-8')
DAY_SECONDS = 86400
BEIJING_OFFSET = 8 * 3600


def day_start(now):
    return now - (now + BEIJING_OFFSET) % DAY_SECONDS


def init_api_keys(conn):
    conn.executescript(SCHEMA)
    with conn:
        conn.execute('BEGIN IMMEDIATE')
        if not conn.execute("SELECT 1 FROM pragma_table_info('api_keys') WHERE name='daily_limit'").fetchone():
            statement = ''
            for line in DAILY_MIGRATION.splitlines(keepends=True):
                statement += line
                if sqlite3.complete_statement(statement):
                    conn.execute(statement)
                    statement = ''


class ApiKeys:
    def __init__(self, connect):
        self.connect = connect

    def list_for(self, owner):
        with closing(self.connect()) as conn:
            today = day_start(int(time.time()))
            rows = conn.execute('''SELECT id, name, prefix, rpm, enabled, created_at, last_used_at, requests,
                                   daily_limit, CASE WHEN day_start=? THEN day_count ELSE 0 END AS daily_used
                                   FROM api_keys WHERE owner=? ORDER BY created_at DESC, rowid DESC''', (today, owner))
            return [dict(dict(row), enabled=bool(row['enabled']), daily_reset=today+DAY_SECONDS,
                         daily_remaining=max(0, row['daily_limit']-row['daily_used'])) for row in rows]

    def create(self, owner, name, rpm, daily_limit, enabled):
        token = 'icp_' + secrets.token_hex(32)
        key_id = uuid.uuid4().hex
        digest = hashlib.sha256(token.encode('ascii')).hexdigest()
        with closing(self.connect()) as conn, conn:
            conn.execute('''INSERT INTO api_keys (id, owner, digest, prefix, name, rpm, daily_limit, enabled, created_at)
                            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)''',
                         (key_id, owner, digest, token[:12], name, rpm, daily_limit or 1000, True if enabled is None else enabled, int(time.time())))
        return {'id': key_id, 'key': token}

    def update(self, owner, key_id, name, rpm, daily_limit, enabled):
        with closing(self.connect()) as conn, conn:
            return conn.execute('UPDATE api_keys SET name=?, rpm=?, daily_limit=COALESCE(?, daily_limit), enabled=COALESCE(?, enabled) WHERE owner=? AND id=?',
                                (name, rpm, daily_limit, enabled, owner, key_id)).rowcount == 1

    def revoke(self, owner, key_id):
        with closing(self.connect()) as conn, conn:
            return conn.execute('DELETE FROM api_keys WHERE owner=? AND id=?', (owner, key_id)).rowcount == 1

    def consume(self, token, active_owners):
        digest = hashlib.sha256(token.encode('utf-8')).hexdigest()
        with closing(self.connect()) as conn, conn:
            conn.execute('BEGIN IMMEDIATE')
            row = conn.execute('''SELECT id, owner, rpm, window_start, window_count, daily_limit, day_start, day_count FROM api_keys
                                  WHERE digest=? AND enabled=1''', (digest,)).fetchone()
            if not row or row['owner'] not in active_owners:
                return 401, {}
            now = int(time.time())
            start = now - now % 60
            used = row['window_count'] if row['window_start'] == start else 0
            today = day_start(now)
            daily_used = row['day_count'] if row['day_start'] == today else 0
            minute_left = max(0, row['rpm'] - used)
            daily_left = max(0, row['daily_limit'] - daily_used)
            charge = int(minute_left > 0 and daily_left > 0)
            headers = {'X-RateLimit-Limit': str(row['rpm']), 'X-RateLimit-Reset': str(start + 60),
                       'X-RateLimit-Remaining': str(minute_left - charge),
                       'X-RateLimit-Daily-Limit': str(row['daily_limit']), 'X-RateLimit-Daily-Reset': str(today + DAY_SECONDS),
                       'X-RateLimit-Daily-Remaining': str(daily_left - charge)}
            if not charge:
                headers['Retry-After'] = str((today + DAY_SECONDS if daily_left == 0 else start + 60) - now)
                return 429, headers
            conn.execute('''UPDATE api_keys SET window_start=?, window_count=?, requests=requests+1,
                            day_start=?, day_count=?, last_used_at=? WHERE id=?''',
                         (start, used + 1, today, daily_used + 1, now, row['id']))
            return 200, headers
