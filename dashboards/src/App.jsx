
import './App.css';
import { useState, useCallback } from 'react';

import PhylogeneticTree from './components/PhylogeneticTree';
import ExperimentOverview from './components/ExperimentOverview';
import GeneDistribution from './components/GeneDistribution';

function App() {
  const [selectedNode, setSelectedNode] = useState(null);
  const [selectedWindowSize, setSelectedWindowSize] = useState(null);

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
                selectedWindowSize={selectedWindowSize}
                onSelectWindowSize={handleWindowSizeSelect}
              />
            </div>

            {selectedWindowSize !== null && (
              <div className="distribution-panel">
                <GeneDistribution
                  organism={selectedNode}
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


