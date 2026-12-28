
import { useEffect, useState } from 'react';
import Papa from 'papaparse';
import OrganismChart from './OrganismChart';
import { normalizeNodeName } from '../data/organismFiles';

function ExperimentOverview({
  organism,
  selectedWindowSize,
  onSelectWindowSize,
}) {
  console.log('[ExperimentOverview] Rendering for:', organism);
  const [summaryData, setSummaryData] = useState([]);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState(null);
  

  useEffect(() => {
    async function loadSummary() {
      try {
        setIsLoading(true);
        setError(null);

        const response = await fetch(
          `${import.meta.env.BASE_URL}/data/experiment-03/summary.csv`
        );

        if (!response.ok) {
          throw new Error('Could not load summary.csv');
        }

        const csvText = await response.text();

        const parsed = Papa.parse(csvText, {
          header: true,
          dynamicTyping: true,
          skipEmptyLines: true,
        });

        if (parsed.errors.length > 0) {
          throw new Error(parsed.errors[0].message);
        }

        setSummaryData(parsed.data);
      } catch (error) {
        setError(error.message);
      } finally {
        setIsLoading(false);
      }
    }

    loadSummary();
  }, []);

  if (isLoading) {
    return <p>Loading experiment overview...</p>;
  }

  if (error) {
    return <p>Error: {error}</p>;
  }

  const normalizedOrganism = normalizeNodeName(organism);

  const organismResults = summaryData.filter(
    (row) => normalizeNodeName(row.organism) === normalizedOrganism
  );

  if (organismResults.length === 0) {
    return (
      <section>
        <h2>Experiment overview: {organism}</h2>
        <p>No experiment results found for this node.</p>
      </section>
    );
  }

  return (
    <section>
      <h2>Experiment overview: {organism}</h2>

      <OrganismChart
        organism={organism}
        results={organismResults}
        selectedWindowSize={selectedWindowSize}
        onSelectWindowSize={onSelectWindowSize}
      />
    </section>
  );
}

export default ExperimentOverview;


