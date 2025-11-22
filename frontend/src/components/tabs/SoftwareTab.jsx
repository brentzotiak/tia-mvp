import React from 'react';
import { FaCode, FaTerminal, FaTools } from 'react-icons/fa';

const SoftwareTab = () => {
  return (
    <div className="h-full flex flex-col bg-white p-6">
      <div className="mb-6">
        <h2 className="text-2xl font-bold text-gray-800 mb-4">Software</h2>
        <p className="text-gray-600 mb-6">
          Control programs, automate tasks, and let Tia help with software development.
        </p>
      </div>

      {/* Feature Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        {/* Program Control */}
        <div className="card">
          <div className="flex items-center gap-3 mb-4">
            <div className="bg-purple-100 p-3 rounded-lg">
              <FaTools className="text-2xl text-purple-600" />
            </div>
            <h3 className="font-bold text-lg">Program Control</h3>
          </div>
          <p className="text-gray-600 text-sm mb-4">
            Grant Tia access to open and control programs on your computer
          </p>
          <button className="btn-primary w-full">Configure Access</button>
        </div>

        {/* Code Assistant */}
        <div className="card">
          <div className="flex items-center gap-3 mb-4">
            <div className="bg-purple-100 p-3 rounded-lg">
              <FaCode className="text-2xl text-purple-600" />
            </div>
            <h3 className="font-bold text-lg">Code Assistant</h3>
          </div>
          <p className="text-gray-600 text-sm mb-4">
            Get help with code, debugging, and software architecture
          </p>
          <button className="btn-primary w-full">Open Code Chat</button>
        </div>

        {/* Terminal Access */}
        <div className="card">
          <div className="flex items-center gap-3 mb-4">
            <div className="bg-purple-100 p-3 rounded-lg">
              <FaTerminal className="text-2xl text-purple-600" />
            </div>
            <h3 className="font-bold text-lg">Terminal</h3>
          </div>
          <p className="text-gray-600 text-sm mb-4">
            Let Tia execute terminal commands (with your permission)
          </p>
          <button className="btn-primary w-full">Enable Terminal</button>
        </div>
      </div>

      {/* Info Section */}
      <div className="mt-8 p-6 bg-purple-50 rounded-lg">
        <h3 className="font-bold text-purple-900 mb-2">Software Features Coming Soon:</h3>
        <ul className="space-y-2 text-sm text-purple-800">
          <li>• Program automation and scripting</li>
          <li>• Local file system access with permissions</li>
          <li>• Development environment integration</li>
          <li>• Task scheduling and monitoring</li>
        </ul>
      </div>
    </div>
  );
};

export default SoftwareTab;
