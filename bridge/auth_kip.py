"""
Updated Auth Endpoints with KIP Integration
Email/password auth + permanent storage in KIP canister
"""

from flask import jsonify, request
import bcrypt
import jwt
from datetime import datetime, timedelta
import os
from database import create_auth_user, get_auth_user, user_exists
from kip_integration import kip_client

JWT_SECRET = os.getenv('JWT_SECRET', 'CHANGE-THIS-IN-PRODUCTION')

def signup_with_kip():
    """
    Email/password signup with KIP canister integration

    Flow:
    1. Validate input
    2. Create user in KIP canister (permanent storage)
    3. Store email/password hash in SQLite (local auth)
    4. Return JWT token
    """
    try:
        data = request.json
        email = data.get('email')
        password = data.get('password')
        name = data.get('name')

        if not email or not password or not name:
            return jsonify({'error': 'Missing required fields'}), 400

        # Check if user already exists in local auth DB
        if user_exists(email):
            return jsonify({'error': 'User already exists'}), 400

        # Hash password
        password_hash = bcrypt.hashpw(password.encode('utf-8'), bcrypt.gensalt())

        # Create user in KIP canister (permanent storage on ICP)
        print(f"Creating user in KIP canister: {name} ({email})")
        kip_user = kip_client.create_user(email, name)

        if not kip_user:
            return jsonify({'error': 'Failed to create user in KIP canister'}), 500

        # Extract principal from KIP response
        principal = str(kip_user['user_principal'])
        print(f"✅ User created in KIP: {principal}")

        # Store email/password mapping in local SQLite
        if not create_auth_user(email, password_hash, principal):
            return jsonify({'error': 'Failed to store auth credentials'}), 500

        print(f"✅ Auth credentials stored in SQLite")

        # Generate JWT
        token = jwt.encode({
            'email': email,
            'principal': principal,
            'exp': datetime.utcnow() + timedelta(days=30)
        }, JWT_SECRET, algorithm='HS256')

        return jsonify({
            'token': token,
            'principal': principal,
            'name': name,
            'message': '✅ Account created permanently on ICP!'
        })

    except Exception as e:
        print(f"Signup error: {e}")
        import traceback
        traceback.print_exc()
        return jsonify({'error': str(e)}), 500


def login_with_kip():
    """
    Email/password login with KIP verification

    Flow:
    1. Verify email/password in SQLite
    2. Get user data from KIP canister
    3. Return JWT token
    """
    try:
        data = request.json
        email = data.get('email')
        password = data.get('password')

        if not email or not password:
            return jsonify({'error': 'Missing email or password'}), 400

        # Get auth user from SQLite
        auth_user = get_auth_user(email)
        if not auth_user:
            return jsonify({'error': 'Invalid credentials'}), 401

        # Verify password
        if not bcrypt.checkpw(password.encode('utf-8'), auth_user['password_hash']):
            return jsonify({'error': 'Invalid credentials'}), 401

        principal = auth_user['principal']

        # Get user data from KIP canister
        kip_user = kip_client.get_user(principal)

        if not kip_user:
            print(f"⚠️  Warning: User exists in auth DB but not in KIP: {principal}")
            # Still allow login, user data will be in KIP from signup

        # Generate JWT
        token = jwt.encode({
            'email': email,
            'principal': principal,
            'exp': datetime.utcnow() + timedelta(days=30)
        }, JWT_SECRET, algorithm='HS256')

        user_name = kip_user['profile']['name'] if kip_user else email

        return jsonify({
            'token': token,
            'principal': principal,
            'name': user_name,
            'token_balance': kip_client.get_token_balance(principal) if kip_user else 0
        })

    except Exception as e:
        print(f"Login error: {e}")
        import traceback
        traceback.print_exc()
        return jsonify({'error': str(e)}), 500


def verify_token_endpoint():
    """Verify JWT token"""
    try:
        auth_header = request.headers.get('Authorization')
        if not auth_header or not auth_header.startswith('Bearer '):
            return jsonify({'error': 'No token provided'}), 401

        token = auth_header.split(' ')[1]

        # Verify token
        payload = jwt.decode(token, JWT_SECRET, algorithms=['HS256'])

        return jsonify({
            'valid': True,
            'principal': payload['principal']
        })

    except jwt.ExpiredSignatureError:
        return jsonify({'error': 'Token expired'}), 401
    except jwt.InvalidTokenError:
        return jsonify({'error': 'Invalid token'}), 401
    except Exception as e:
        print(f"Verify error: {e}")
        return jsonify({'error': str(e)}), 500
