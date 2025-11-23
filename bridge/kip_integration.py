"""
KIP Canister Integration for Flask Backend
Handles permanent user storage on Internet Computer
"""

from ic.agent import Agent
from ic.identity import Identity
from ic.client import Client
from ic.candid import Types
import os

# KIP Canister Configuration
KIP_CANISTER_ID = "khojj-syaaa-aaaao-a4uja-cai"
IC_NETWORK_URL = "https://ic0.app"

class KIPClient:
    """Client for interacting with KIP canister"""

    def __init__(self):
        # Create anonymous identity for now (can use specific identity later)
        self.identity = Identity.anonymous()
        self.agent = Agent(self.identity, IC_NETWORK_URL)
        self.canister_id = KIP_CANISTER_ID

    def create_user(self, email, name, principal_str=None):
        """
        Create user in KIP canister

        Args:
            email: User email
            name: User name
            principal_str: Optional principal string (generated if not provided)

        Returns:
            dict: User data from KIP canister or None on error
        """
        try:
            # Create UserProfile record
            user_profile = {
                'name': name,
                'email': [email],  # Optional type in Candid
                'timezone': 'UTC',
                'use_case': 'TIA Assistant',
                'created_at': int(datetime.utcnow().timestamp() * 1000000000)  # nanoseconds
            }

            # Call create_user on KIP canister
            result = self.agent.update_raw(
                self.canister_id,
                'create_user',
                Types.Record(user_profile)
            )

            if result and 'Ok' in result:
                return result['Ok']
            else:
                error = result.get('Err', 'Unknown error') if result else 'No response'
                print(f"KIP create_user error: {error}")
                return None

        except Exception as e:
            print(f"Error calling KIP create_user: {e}")
            return None

    def get_user(self, principal_str):
        """
        Get user from KIP canister

        Args:
            principal_str: Principal string

        Returns:
            dict: User data or None if not found
        """
        try:
            from ic.principal import Principal
            principal = Principal.from_str(principal_str)

            result = self.agent.query_raw(
                self.canister_id,
                'get_user',
                principal
            )

            if result and 'Ok' in result:
                return result['Ok']
            else:
                return None

        except Exception as e:
            print(f"Error calling KIP get_user: {e}")
            return None

    def get_token_balance(self, principal_str):
        """Get user's token balance"""
        try:
            from ic.principal import Principal
            principal = Principal.from_str(principal_str)

            result = self.agent.query_raw(
                self.canister_id,
                'get_token_balance',
                principal
            )

            if result and 'Ok' in result:
                return result['Ok']
            return 0

        except Exception as e:
            print(f"Error getting token balance: {e}")
            return 0

    def add_tokens(self, principal_str, amount):
        """Add tokens to user's balance"""
        try:
            from ic.principal import Principal
            principal = Principal.from_str(principal_str)

            result = self.agent.update_raw(
                self.canister_id,
                'add_tokens',
                principal,
                amount
            )

            return 'Ok' in result if result else False

        except Exception as e:
            print(f"Error adding tokens: {e}")
            return False

# Global KIP client instance
kip_client = KIPClient()
