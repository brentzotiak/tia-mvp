/**
 * TIA MVP - ICP Canister Integration
 * KIP (Keep Internet Personal) Canister Service
 * Canister ID: khojj-syaaa-aaaao-a4uja-cai
 */

import { Actor, HttpAgent } from '@dfinity/agent';
import { Principal } from '@dfinity/principal';

// Canister ID on IC mainnet
const CANISTER_ID = 'khojj-syaaa-aaaao-a4uja-cai';

// Candid Interface Definition (from kip-wasm.did)
const idlFactory = ({ IDL }) => {
  const UserProfile = IDL.Record({
    name: IDL.Text,
    email: IDL.Opt(IDL.Text),
    timezone: IDL.Text,
    use_case: IDL.Text,
    created_at: IDL.Nat64,
  });

  const CapabilitySettings = IDL.Record({
    voice_input: IDL.Bool,
    voice_output: IDL.Bool,
    premium_voice: IDL.Bool,
    video_generation: IDL.Bool,
    image_generation: IDL.Bool,
  });

  const User = IDL.Record({
    user_principal: IDL.Principal,
    profile: UserProfile,
    token_balance: IDL.Nat64,
    skills_enabled: IDL.Vec(IDL.Text),
    is_admin: IDL.Bool,
    tia_os_gospel: IDL.Text,
  });

  const Result = IDL.Variant({
    Ok: User,
    Err: IDL.Text,
  });

  const ResultOk = IDL.Variant({
    Ok: IDL.Null,
    Err: IDL.Text,
  });

  const ResultBalance = IDL.Variant({
    Ok: IDL.Nat64,
    Err: IDL.Text,
  });

  const ResultSkills = IDL.Variant({
    Ok: IDL.Vec(IDL.Text),
    Err: IDL.Text,
  });

  const ResultGospel = IDL.Variant({
    Ok: IDL.Text,
    Err: IDL.Text,
  });

  const Skill = IDL.Record({
    id: IDL.Text,
    name: IDL.Text,
    description: IDL.Text,
    version: IDL.Text,
    status: IDL.Text,
    source: IDL.Text,
    cues: IDL.Vec(IDL.Text),
    requires: IDL.Opt(IDL.Text),
    instructions_chars: IDL.Nat32,
    registered_at: IDL.Nat64,
  });

  return IDL.Service({
    // User Management
    create_user: IDL.Func([UserProfile], [Result], []),
    get_user: IDL.Func([IDL.Principal], [Result], ['query']),
    update_profile: IDL.Func([UserProfile], [Result], []),

    // Token Management
    get_token_balance: IDL.Func([IDL.Principal], [ResultBalance], ['query']),
    add_tokens: IDL.Func([IDL.Principal, IDL.Nat64], [ResultOk], []),
    deduct_tokens: IDL.Func([IDL.Principal, IDL.Nat64], [ResultOk], []),

    // Skills Management
    toggle_skill: IDL.Func([IDL.Text], [ResultSkills], []),

    // Capabilities Management
    update_capabilities: IDL.Func([CapabilitySettings], [ResultOk], []),

    // Admin Functions
    is_admin: IDL.Func([IDL.Principal], [IDL.Bool], ['query']),
    get_user_count: IDL.Func([], [IDL.Nat64], ['query']),

    // Gospel Functions
    get_gospel: IDL.Func([], [IDL.Text], ['query']),
    update_gospel: IDL.Func([IDL.Text], [ResultGospel], []),

    // Skills registry — the real list the canister loads (skills/<name>/SKILL.md)
    skills_registry: IDL.Func([], [IDL.Vec(Skill)], ['query']),
    get_enabled_skills: IDL.Func([IDL.Principal], [ResultSkills], ['query']),
  });
};

// Create HTTP Agent
const agent = new HttpAgent({
  host: 'https://ic0.app',
});

// In development, fetch root key (NOT needed in production)
// agent.fetchRootKey();

// Create Actor (canister interface)
export const kipCanister = Actor.createActor(idlFactory, {
  agent,
  canisterId: CANISTER_ID,
});

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/**
 * Get user from ICP canister
 */
export async function getUserFromICP(principalString) {
  try {
    const principal = Principal.fromText(principalString);
    const result = await kipCanister.get_user(principal);

    if (result.Ok) {
      return {
        success: true,
        user: {
          principal: principalString,
          name: result.Ok.profile.name,
          email: result.Ok.profile.email[0] || null,
          timezone: result.Ok.profile.timezone,
          useCase: result.Ok.profile.use_case,
          tokenBalance: Number(result.Ok.token_balance),
          skillsEnabled: result.Ok.skills_enabled,
          isAdmin: result.Ok.is_admin,
          gospel: result.Ok.tia_os_gospel,
        }
      };
    } else {
      return {
        success: false,
        error: result.Err
      };
    }
  } catch (error) {
    console.error('Error fetching user from ICP:', error);
    return {
      success: false,
      error: error.message
    };
  }
}

/**
 * Create user on ICP canister
 */
export async function createUserOnICP(profile) {
  try {
    const userProfile = {
      name: profile.name,
      email: profile.email ? [profile.email] : [],
      timezone: profile.timezone || 'America/New_York',
      use_case: profile.useCase || 'personal',
      created_at: BigInt(Date.now()),
    };

    const result = await kipCanister.create_user(userProfile);

    if (result.Ok) {
      return {
        success: true,
        user: {
          principal: result.Ok.user_principal.toText(),
          name: result.Ok.profile.name,
          email: result.Ok.profile.email[0] || null,
          tokenBalance: Number(result.Ok.token_balance),
          isAdmin: result.Ok.is_admin,
        }
      };
    } else {
      return {
        success: false,
        error: result.Err
      };
    }
  } catch (error) {
    console.error('Error creating user on ICP:', error);
    return {
      success: false,
      error: error.message
    };
  }
}

/**
 * Get Gospel from ICP canister
 */
export async function getGospelFromICP() {
  try {
    const gospel = await kipCanister.get_gospel();
    return {
      success: true,
      gospel
    };
  } catch (error) {
    console.error('Error fetching Gospel from ICP:', error);
    return {
      success: false,
      error: error.message
    };
  }
}

/**
 * Get token balance from ICP
 */
export async function getTokenBalanceFromICP(principalString) {
  try {
    const principal = Principal.fromText(principalString);
    const result = await kipCanister.get_token_balance(principal);

    if (result.Ok !== undefined) {
      return {
        success: true,
        balance: Number(result.Ok)
      };
    } else {
      return {
        success: false,
        error: result.Err
      };
    }
  } catch (error) {
    console.error('Error fetching token balance from ICP:', error);
    return {
      success: false,
      error: error.message
    };
  }
}

/**
 * Check if admin
 */
export async function checkIsAdmin(principalString) {
  try {
    const principal = Principal.fromText(principalString);
    const isAdmin = await kipCanister.is_admin(principal);
    return {
      success: true,
      isAdmin
    };
  } catch (error) {
    console.error('Error checking admin status:', error);
    return {
      success: false,
      error: error.message
    };
  }
}

/**
 * Get user count
 */
export async function getUserCount() {
  try {
    const count = await kipCanister.get_user_count();
    return {
      success: true,
      count: Number(count)
    };
  } catch (error) {
    console.error('Error getting user count:', error);
    return {
      success: false,
      error: error.message
    };
  }
}

/**
 * Toggle skill
 */
export async function toggleSkill(skillName) {
  try {
    const result = await kipCanister.toggle_skill(skillName);

    if (result.Ok) {
      return {
        success: true,
        skills: result.Ok
      };
    } else {
      return {
        success: false,
        error: result.Err
      };
    }
  } catch (error) {
    console.error('Error toggling skill:', error);
    return {
      success: false,
      error: error.message
    };
  }
}

/**
 * Update capabilities
 */
export async function updateCapabilities(capabilities) {
  try {
    const result = await kipCanister.update_capabilities(capabilities);

    if (result.Ok !== undefined) {
      return { success: true };
    } else {
      return {
        success: false,
        error: result.Err
      };
    }
  } catch (error) {
    console.error('Error updating capabilities:', error);
    return {
      success: false,
      error: error.message
    };
  }
}

export default kipCanister;

/**
 * The skills the canister actually loads. Settings used to show a hardcoded list
 * of three skills that matched nothing on the canister; this is the registry.
 */
export async function getSkillsFromICP() {
  try {
    const skills = await kipCanister.skills_registry();
    return { success: true, skills };
  } catch (error) {
    console.error('Failed to load skills registry from ICP:', error);
    return { success: false, error: error.message, skills: [] };
  }
}
