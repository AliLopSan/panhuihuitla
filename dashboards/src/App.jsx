// Main application component for the dashboard. It manages the state of the selected experiment, node, and window size, and renders the appropriate components based on user interactions.
import './App.css';
import { useState, useCallback } from 'react';

import PhylogeneticTree from './components/PhylogeneticTree';
import ExperimentOverview from './components/ExperimentOverview';
import GeneDistribution from './components/GeneDistribution';

const EXPERIMENTS = {
  'experiment-03': {
    label: 'Unfiltered MST peeling results (OLD)',
  },
  'experiment-04': {
    label: 'Filtered peeling results (NEW)',
  },
};

function App() {
  const [selectedExperiment, setSelectedExperiment] = useState('experiment-03');
  const [selectedNode, setSelectedNode] = useState(null);
  const [selectedWindowSize, setSelectedWindowSize] = useState(null);

  const handleExperimentChange = (event) => {
    setSelectedExperiment(event.target.value);
    setSelectedWindowSize(null);
  };

  const handleNodeSelect = useCallback((node) => {
    setSelectedNode(node);
    setSelectedWindowSize(null);
  }, []);

  const handleWindowSizeSelect = useCallback((windowSize) => {
    setSelectedWindowSize(windowSize);
  }, []);

  const dashboardClasses = [
    'dashboard',
    selectedNode && 'has-selection',
    selectedWindowSize !== null && 'has-distribution',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <main className="app">
      <header className="app-header">
        <h1>Panhuihuitla</h1>
        <p>
          MST Peeling results using generalized adjacencies
          with variable window sizes.
        </p>

        <div className="experiment-selector">
          <label htmlFor="experiment-select">
            Choose results to visualize:
          </label>

          <select
            id="experiment-select"
            value={selectedExperiment}
            onChange={handleExperimentChange}
          >
            {Object.entries(EXPERIMENTS).map(([id, experiment]) => (
              <option key={id} value={id}>
                {experiment.label}
              </option>
            ))}
          </select>
        </div>
      </header>

      <div className={dashboardClasses}>
        <div className="tree-panel">
          <PhylogeneticTree onSelectNode={handleNodeSelect} />
        </div>

        {selectedNode && (
          <div className="visualization-panel">
            <div className="overview-panel">
              <ExperimentOverview
                organism={selectedNode}
                experiment={selectedExperiment}
                selectedWindowSize={selectedWindowSize}
                onSelectWindowSize={handleWindowSizeSelect}
              />
            </div>

            {selectedWindowSize !== null && (
              <div className="distribution-panel">
                <GeneDistribution
                  organism={selectedNode}
                  experiment={selectedExperiment}
                  windowSize={selectedWindowSize}
                />
              </div>
            )}
          </div>
        )}
      </div>
    </main>
  );
}

export default App;


