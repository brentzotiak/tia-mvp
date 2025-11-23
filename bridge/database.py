"""
Database module for TIA Backend
Stores password hashes and email->principal mappings
User data stored in KIP canister on ICP
"""

import sqlite3
from datetime import datetime
import os

DB_PATH = os.path.join(os.path.dirname(__file__), 'tia_auth.db')

def init_db():
    """Initialize SQLite database"""
    conn = sqlite3.connect(DB_PATH)
    cursor = conn.cursor()

    # Create auth table for email/password login
    cursor.execute('''
        CREATE TABLE IF NOT EXISTS auth_users (
            email TEXT PRIMARY KEY,
            password_hash BLOB NOT NULL,
            principal TEXT NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
    ''')

    conn.commit()
    conn.close()
    print(f"✅ Database initialized at {DB_PATH}")

def create_auth_user(email, password_hash, principal):
    """Store email/password auth mapping"""
    try:
        conn = sqlite3.connect(DB_PATH)
        cursor = conn.cursor()

        cursor.execute('''
            INSERT INTO auth_users (email, password_hash, principal)
            VALUES (?, ?, ?)
        ''', (email, password_hash, principal))

        conn.commit()
        conn.close()
        return True
    except sqlite3.IntegrityError:
        return False  # User already exists
    except Exception as e:
        print(f"Database error: {e}")
        return False

def get_auth_user(email):
    """Get auth user by email"""
    try:
        conn = sqlite3.connect(DB_PATH)
        cursor = conn.cursor()

        cursor.execute('''
            SELECT email, password_hash, principal, created_at
            FROM auth_users
            WHERE email = ?
        ''', (email,))

        row = cursor.fetchone()
        conn.close()

        if row:
            return {
                'email': row[0],
                'password_hash': row[1],
                'principal': row[2],
                'created_at': row[3]
            }
        return None
    except Exception as e:
        print(f"Database error: {e}")
        return None

def user_exists(email):
    """Check if user exists"""
    return get_auth_user(email) is not None

# Initialize database on import
init_db()
