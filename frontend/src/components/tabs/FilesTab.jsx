import React, { useState } from 'react';
import { FaUpload, FaFile, FaFolder } from 'react-icons/fa';

const FilesTab = () => {
  const [files, setFiles] = useState([]);

  const handleFileUpload = (e) => {
    const uploadedFiles = Array.from(e.target.files);
    console.log('Files uploaded:', uploadedFiles);
    // File processing logic to be implemented
  };

  return (
    <div className="h-full flex flex-col bg-white p-6">
      <div className="mb-6">
        <h2 className="text-2xl font-bold text-gray-800 mb-4">Files</h2>
        <p className="text-gray-600 mb-4">
          Upload files for Tia to analyze, process, or extract information from.
        </p>

        {/* Upload Area */}
        <div className="border-2 border-dashed border-gray-300 rounded-lg p-8 text-center hover:border-purple-600 transition-colors cursor-pointer">
          <input
            type="file"
            multiple
            onChange={handleFileUpload}
            className="hidden"
            id="file-upload"
          />
          <label htmlFor="file-upload" className="cursor-pointer">
            <FaUpload className="text-5xl text-gray-400 mb-4 mx-auto" />
            <p className="text-gray-600 mb-2">
              <span className="text-purple-600 font-medium">Click to upload</span> or drag and drop
            </p>
            <p className="text-sm text-gray-500">PDF, images, documents, spreadsheets...</p>
          </label>
        </div>
      </div>

      {/* Files List */}
      <div className="flex-1 overflow-y-auto">
        {files.length === 0 ? (
          <div className="text-center text-gray-400 mt-12">
            <FaFolder className="text-5xl mb-4 mx-auto" />
            <p>No files uploaded yet</p>
            <p className="text-sm mt-2">Upload files to get started</p>
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {files.map((file, index) => (
              <div key={index} className="card flex items-center gap-3">
                <FaFile className="text-3xl text-purple-600" />
                <div className="flex-1 min-w-0">
                  <p className="font-medium truncate">{file.name}</p>
                  <p className="text-sm text-gray-500">{(file.size / 1024).toFixed(2)} KB</p>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
};

export default FilesTab;
