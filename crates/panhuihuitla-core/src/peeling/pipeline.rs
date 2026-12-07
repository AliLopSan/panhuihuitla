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

    // Phase 1: Build the initial pangenome using MST assignment
    let assignment = assign_genomes(
        source,
        pangenome_id.clone(),
        id_pool,
    )?;

    let initial_pangenome = assignment.pangenome;

    println!("\t Initial pangenome built succesfully ...");
    println!(
        "\t Initial Pangenome '{}' has {} genome(s).",
        initial_pangenome.id(),
        initial_pangenome.len()
    );

    initial_pangenome.check_integrity()?;

    // Phase 2: Refine the initial pangenome using residual adjacencies.
    println!("\t PHASE 2: Initial Pangenome refinement.");
    let refined_pangenome = refine(
        source,
        &initial_pangenome,
        id_pool,
    )?;

    // Phase 3: Validate the final result.
    refined_pangenome.check_integrity()?;

    println!("\t Succesfully refined.");

    Ok(refined_pangenome)
}