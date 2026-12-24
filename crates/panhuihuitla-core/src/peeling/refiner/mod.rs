//! Pangenome refinement.
//!
//! Takes the initial pangenome estimate and the residual edge
//! multiplicities produced by peeling.
//!
//! The refiner attempts to:
//! 1. Add residual edges to suitable existing genomes.
//! 2. Create new genomes when no existing genome can accommodate them.

pub mod sequential;

pub struct PangenomeRefiner;
