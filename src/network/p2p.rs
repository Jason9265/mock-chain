//! P2P Network module for blockchain

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::net::SocketAddr;
use tokio::sync::mpsc;
use serde::{Deserialize, Serialize};
use libp2p::{
    PeerId,
    Multiaddr,
    identity::Keypair,
    core::transport::OrTransport,
    tcp::Config as TcpConfig,
    noise,
    yamux,
    gossipsub,
    swarm::SwarmBuilder,
};

use crate::block::Block;
use crate::chain::SharedChain;

/// Network message types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetworkMessage {
    /// New block announcement
    Block(Block),
    /// Transaction announcement
    Transaction(crate::block::Transaction),
    /// Request blocks
    RequestBlocks {
        start: u64,
        end: u64,
    },
    /// Response with blocks
    ResponseBlocks(Vec<Block>),
    /// Ping message
    Ping,
    /// Pong message
    Pong,
}

/// P2P Network configuration
#[derive(Debug, Clone)]
pub struct NetworkConfig {
    pub listen_addr: String,
    pub port: u16,
    pub boot_nodes: Vec<String>,
    pub max_peers: usize,
    pub enable_mdns: bool,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        NetworkConfig {
            listen_addr: "/ip4/0.0.0.0".to_string(),
            port: 30303,
            boot_nodes: vec![],
            max_peers: 50,
            enable_mdns: true,
        }
    }
}

/// Peer information
#[derive(Debug, Clone)]
pub struct PeerInfo {
    pub peer_id: PeerId,
    pub address: Multiaddr,
    pub last_seen: std::time::Instant,
    pub blocks_synced: u64,
}

/// Network manager
pub struct Network {
    config: NetworkConfig,
    peers: Arc<RwLock<HashMap<PeerId, PeerInfo>>>,
    chain: SharedChain,
    local_peer_id: PeerId,
    // Note: Full libp2p Swarm would be initialized in real implementation
}

impl Network {
    pub fn new(config: NetworkConfig, chain: SharedChain) -> Self {
        // Generate random keypair for this node
        let keypair = Keypair::generate_ed25519();
        let local_peer_id = PeerId::from(keypair.public());

        Network {
            config,
            peers: Arc::new(RwLock::new(HashMap::new())),
            chain,
            local_peer_id,
        }
    }

    /// Get local peer ID
    pub fn peer_id(&self) -> &PeerId {
        &self.local_peer_id
    }

    /// Add a peer
    pub fn add_peer(&self, peer_id: PeerId, address: Multiaddr) {
        let info = PeerInfo {
            peer_id,
            address,
            last_seen: std::time::Instant::now(),
            blocks_synced: 0,
        };
        self.peers.write().unwrap().insert(peer_id, info);
    }

    /// Remove a peer
    pub fn remove_peer(&self, peer_id: &PeerId) {
        self.peers.write().unwrap().remove(peer_id);
    }

    /// Get peer count
    pub fn peer_count(&self) -> usize {
        self.peers.read().unwrap().len()
    }

    /// Get all peers
    pub fn get_peers(&self) -> Vec<PeerInfo> {
        self.peers.read().unwrap().values().cloned().collect()
    }

    /// Broadcast block to all peers
    pub fn broadcast_block(&self, block: Block) {
        let peers = self.peers.read().unwrap();
        log::info!("Broadcasting block {} to {} peers", block.header.block_number, peers.len());
        // In real implementation, would send to all connected peers
    }

    /// Broadcast transaction to all peers
    pub fn broadcast_transaction(&self, tx: crate::block::Transaction) {
        let peers = self.peers.read().unwrap();
        log::info!("Broadcasting transaction to {} peers", peers.len());
    }

    /// Sync blocks from peer
    pub async fn sync_blocks(&self, peer_id: &PeerId, start: u64, end: u64) -> Vec<Block> {
        // Request blocks from peer
        // In real implementation, would make actual network request
        log::info!("Requesting blocks {} to {} from peer {:?}", start, end, peer_id);
        vec![]
    }

    /// Start network server
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        let addr = format!("{}:{}", self.config.listen_addr, self.config.port);
        log::info!("Starting P2P network on {}", addr);
        // In real implementation, would start libp2p swarm
        Ok(())
    }
}

/// Network statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStats {
    pub peer_count: usize,
    pub blocks_received: u64,
    pub blocks_sent: u64,
    pub transactions_received: u64,
    pub transactions_sent: u64,
}

impl Network {
    pub fn get_stats(&self) -> NetworkStats {
        NetworkStats {
            peer_count: self.peer_count(),
            blocks_received: 0,
            blocks_sent: 0,
            transactions_received: 0,
            transactions_sent: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_creation() {
        let chain = crate::chain::new_chain();
        let config = NetworkConfig::default();
        let network = Network::new(config, chain);
        assert_eq!(network.peer_count(), 0);
    }
}