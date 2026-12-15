
import { useEffect, useMemo, useState } from 'react';
import Papa from 'papaparse';
import OrganismChart from './OrganismChart';

function ExperimentOverview() {
  const [summaryData, setSummaryData] = useState([]);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState(null);

  useEffect(() => {
    async function loadSummary() {
      try {
        const response = await fetch(
          '/data/experiment-02/summary.csv'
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

  const organisms = useMemo(() => {
    return summaryData.reduce((groups, row) => {
      if (!groups[row.organism]) {
        groups[row.organism] = [];
      }

      groups[row.organism].push(row);
      return groups;
    }, {});
  }, [summaryData]);

  if (isLoading) {
    return <p>Loading experiment overview...</p>;
  }

  if (error) {
    return <p>Error: {error}</p>;
  }

  return (
    <section>
      <h2>Experiment overview</h2>

      {Object.entries(organisms)
        .sort(([a], [b]) => a.localeCompare(b))
        .map(([organism, results]) => (
          <OrganismChart
            key={organism}
            organism={organism}
            results={results}
          />
        ))}
    </section>
  );
}

export default ExperimentOverview;

