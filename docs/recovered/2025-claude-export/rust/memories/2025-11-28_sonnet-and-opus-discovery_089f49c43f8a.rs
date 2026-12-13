// BEFORE (separate canister):
let memories = ic_cdk::call(
    MEMORIES_CANISTER_ID,  // ← External call!
    "get_memories",
    (user,)
).await?;  // Slow, requires consensus

// NOW (Knowledge Graph in KIP):
let memories = self.knowledge_graph.query(
    "QUERY Proposition(user, 'remembers', *)"
);  // ← Internal query! Instant!
