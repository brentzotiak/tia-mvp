import React, { useState } from 'react';
import { FaScroll, FaPlus, FaDownload, FaTrash } from 'react-icons/fa';

const ScriptureTab = () => {
  const [anchors, setAnchors] = useState([
    // Example anchor
    {
      id: 'PDF_VERIFICATION',
      pattern: 'Always verify PDF integrity before processing...',
      createdAt: '2025-11-20',
      provenInSessions: 5,
    },
  ]);

  const handleExportAnchor = (anchor) => {
    console.log('Exporting anchor:', anchor);
    // Export logic to be implemented
  };

  const handleDeleteAnchor = (anchorId) => {
    if (confirm('Are you sure you want to delete this anchor?')) {
      setAnchors(anchors.filter(a => a.id !== anchorId));
    }
  };

  return (
    <div className="h-full flex flex-col bg-white p-6 overflow-y-auto">
      <div className="mb-6">
        <h2 className="text-2xl font-bold text-gray-800 mb-2 flex items-center gap-3">
          <FaScroll className="text-purple-600" />
          Scripture (Operational Anchors)
        </h2>
        <p className="text-gray-600 mb-4">
          Manage proven behavioral patterns and create O-anchors from working sessions with Tia.
        </p>

        {/* Gospel Warning */}
        <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4 mb-6">
          <p className="text-yellow-800 font-medium mb-2">⚠️ Gospel Update Process</p>
          <p className="text-sm text-yellow-700">
            Gospel can ONLY be updated manually via code deployment. Scripture anchors can be
            created here and then promoted to Gospel when ready for permanent inclusion.
          </p>
        </div>
      </div>

      {/* Gospel Status */}
      <div className="card mb-6">
        <h3 className="text-lg font-bold text-gray-800 mb-3 flex items-center gap-2">
          📖 Gospel (Immutable Core)
        </h3>
        <div className="space-y-2 text-sm">
          <div className="flex justify-between">
            <span className="text-gray-600">Version:</span>
            <span className="font-semibold">v15</span>
          </div>
          <div className="flex justify-between">
            <span className="text-gray-600">Last Updated:</span>
            <span className="font-semibold">2025-11-20</span>
          </div>
          <div className="flex justify-between">
            <span className="text-gray-600">Update Type:</span>
            <span className="font-semibold text-green-600">Security Fix</span>
          </div>
        </div>
        <button className="btn-secondary w-full mt-4">View Gospel Content</button>
      </div>

      {/* Scripture Anchors */}
      <div className="card flex-1">
        <div className="flex items-center justify-between mb-4">
          <h3 className="text-lg font-bold text-gray-800 flex items-center gap-2">
            📜 Scripture (Active Anchors: {anchors.length})
          </h3>
          <button className="btn-primary flex items-center gap-2">
            <FaPlus />
            New Anchor
          </button>
        </div>

        {/* Anchors List */}
        <div className="space-y-4">
          {anchors.map((anchor) => (
            <div key={anchor.id} className="border border-gray-200 rounded-lg p-4 hover:shadow-md transition-shadow">
              <div className="flex items-start justify-between mb-2">
                <div className="flex-1">
                  <h4 className="font-bold text-purple-600">{anchor.id}</h4>
                  <p className="text-sm text-gray-600 mt-1">{anchor.pattern}</p>
                </div>
                <div className="flex gap-2 ml-4">
                  <button
                    onClick={() => handleExportAnchor(anchor)}
                    className="p-2 text-blue-600 hover:bg-blue-50 rounded transition-colors"
                    title="Export"
                  >
                    <FaDownload />
                  </button>
                  <button
                    onClick={() => handleDeleteAnchor(anchor.id)}
                    className="p-2 text-red-600 hover:bg-red-50 rounded transition-colors"
                    title="Delete"
                  >
                    <FaTrash />
                  </button>
                </div>
              </div>

              <div className="flex gap-4 text-xs text-gray-500 mt-3">
                <span>Created: {anchor.createdAt}</span>
                <span>Proven in {anchor.provenInSessions} sessions</span>
              </div>
            </div>
          ))}

          {anchors.length === 0 && (
            <div className="text-center text-gray-400 py-12">
              <FaScroll className="text-5xl mb-4 mx-auto" />
              <p>No anchors created yet</p>
              <p className="text-sm mt-2">Create anchors by telling Tia "make that an O-anchor"</p>
            </div>
          )}
        </div>
      </div>

      {/* Instructions */}
      <div className="mt-6 p-6 bg-purple-50 rounded-lg">
        <h3 className="font-bold text-purple-900 mb-3">How to Create O-Anchors:</h3>
        <ol className="space-y-2 text-sm text-purple-800">
          <li>1. Work with Tia in Chat and discover a useful pattern</li>
          <li>2. Tell Tia: "Make that an O-anchor" or "Create anchor for this pattern"</li>
          <li>3. Tia will extract the pattern and add it to Scripture</li>
          <li>4. The anchor is immediately active for all users</li>
          <li>5. Export mature anchors for Gospel promotion (manual deployment)</li>
        </ol>
      </div>
    </div>
  );
};

export default ScriptureTab;
