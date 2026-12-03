use crate::datastructures::pangenome::Pangenome;
use crate::datastructures::genome::WeightedAdjacencyGraph;
use crate::peeling::peeler::assignment::assign_genomes;
use crate::peeling::refiner::sequential::refine;
use crate::tools::id_pool::GlobalIDPool;

pub fn run_mst_inference(
    source: &WeightedAdjacencyGraph,
    pangenome_id: impl Into<String>,
    id_pool: &mut GlobalIDPool,
) -> Result<Pangenome, String> {
    let pangenome_id = pangenome_id.into();

    // Phase 1: Build the initial pangenome using MST assignment.
    let assignment = assign_genomes(
        source,
        pangenome_id.clone(),
        id_pool,
    )?;

    let initial_pangenome = assignment.pangenome;

    initial_pangenome.check_integrity()?;

    // Phase 2: Refine the initial pangenome using residual adjacencies.
    let refined_pangenome = refine(
        source,
        &initial_pangenome,
        id_pool,
    )?;

    // Phase 3: Validate the final result.
    refined_pangenome.check_integrity()?;

    Ok(refined_pangenome)
}