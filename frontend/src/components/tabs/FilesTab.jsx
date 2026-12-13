import React, { useCallback, useEffect, useState } from 'react';
import { FaUpload, FaFile, FaFolder, FaDownload, FaTrash, FaSpinner } from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { filesList, uploadFile, readFile, deleteFile } from '../../services/tia';

/**
 * Files.
 *
 * Uploads used to stop at a `console.log`. They now go into the canister's own
 * stable memory, per account, and the page says exactly that — there is no asset
 * canister or bridge behind this any more, so "where did my bytes go" has one
 * honest answer. One upload is capped at 2 MB (the IC's ingress limit), 8 MB per
 * account, and a download is a query, so reading a file back costs no cycles.
 */

const MAX_BYTES = 2_000_000;

const human = (bytes) => {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
};

const FilesTab = () => {
  const { identity } = useAuth();
  const [files, setFiles] = useState([]);
  const [usage, setUsage] = useState({ used: 0, limit: 0 });
  const [status, setStatus] = useState('Loading your files…');
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const listing = await filesList(identity);
      setFiles(listing.files || []);
      setUsage({ used: Number(listing.bytes_used || 0), limit: Number(listing.bytes_limit || 0) });
      const n = (listing.files || []).length;
      setStatus(n ? `${n} file${n === 1 ? '' : 's'} in your account.` : 'No files yet — drop one in.');
    } catch (e) {
      setStatus(`Could not read the file shelf: ${e.message}`);
    }
  }, [identity]);

  useEffect(() => {
    load();
  }, [load]);

  const onUpload = async (event) => {
    const chosen = Array.from(event.target.files || []);
    if (!chosen.length) return;
    setBusy(true);
    try {
      for (const file of chosen) {
        if (file.size > MAX_BYTES) {
          setStatus(`“${file.name}” is ${human(file.size)} — a single upload is capped at ${human(MAX_BYTES)}.`);
          continue;
        }
        const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
        await uploadFile(identity, file.name, file.type || 'application/octet-stream', bytes);
      }
      await load();
      setStatus('Uploaded into the canister’s stable memory.');
    } catch (e) {
      setStatus(`Upload failed: ${e.message}`);
    } finally {
      setBusy(false);
      event.target.value = '';
    }
  };

  const download = async (file) => {
    setBusy(true);
    try {
      const bytes = await readFile(identity, file.id);
      if (!bytes) throw new Error('the canister returned no bytes');
      const blob = new Blob([new Uint8Array(bytes)], { type: file.content_type });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = file.name;
      a.click();
      URL.revokeObjectURL(url);
      setStatus(`Downloaded ${file.name} — ${human(file.bytes)} read back from the canister.`);
    } catch (e) {
      setStatus(`Download failed: ${e.message}`);
    } finally {
      setBusy(false);
    }
  };

  const remove = async (file) => {
    try {
      await deleteFile(identity, file.id);
      await load();
      setStatus(`Deleted ${file.name}.`);
    } catch (e) {
      setStatus(`Could not delete it: ${e.message}`);
    }
  };

  const pct = usage.limit ? Math.round((usage.used / usage.limit) * 100) : 0;

  return (
    <div className="h-full flex flex-col bg-slate-950 text-slate-100 p-6 overflow-y-auto">
      <div className="mb-6">
        <h2 className="text-2xl font-bold mb-1">Files</h2>
        <p className="text-slate-400 text-sm mb-4">
          Uploads are stored in this canister’s stable memory for your account — no third party, no bridge.
          One file up to {human(MAX_BYTES)}, {human(usage.limit || 8_000_000)} in total.
        </p>

        <label className="block border-2 border-dashed border-slate-700 hover:border-purple-500 rounded-lg p-8 text-center cursor-pointer transition">
          <input type="file" multiple onChange={onUpload} className="hidden" disabled={busy} />
          <div className="text-4xl mb-2 text-slate-500">
            {busy ? <FaSpinner className="animate-spin mx-auto" /> : <FaUpload className="mx-auto" />}
          </div>
          <p className="text-slate-300">
            <span className="text-purple-400 font-medium">Click to upload</span> or drop a file
          </p>
          <p className="text-xs text-slate-500 mt-1">Any type. Audio for the Music Studio, images, documents.</p>
        </label>

        <div className="mt-3">
          <div className="flex justify-between text-xs text-slate-500 mb-1">
            <span>{status}</span>
            <span>{human(usage.used)} / {human(usage.limit || 8_000_000)}</span>
          </div>
          <div className="h-1.5 rounded bg-slate-800 overflow-hidden">
            <div className="h-full bg-purple-600" style={{ width: `${Math.min(100, pct)}%` }} />
          </div>
        </div>
      </div>

      <div className="flex-1">
        {files.length === 0 ? (
          <div className="text-center text-slate-600 mt-10">
            <FaFolder className="text-5xl mb-3 mx-auto" />
            <p>No files uploaded yet</p>
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
            {files.map((file) => (
              <div key={file.id} className="bg-slate-900 border border-slate-800 rounded-lg p-3 flex items-start gap-3">
                <FaFile className="text-2xl text-purple-400 mt-1" />
                <div className="flex-1 min-w-0">
                  <p className="font-medium truncate" title={file.name}>{file.name}</p>
                  <p className="text-xs text-slate-500">
                    {human(Number(file.bytes))} · {new Date(Number(file.uploaded_at) / 1e6).toLocaleString()}
                  </p>
                  <p className="text-[11px] text-slate-600 mt-1">{file.stored_in}</p>
                </div>
                <div className="flex flex-col gap-1">
                  <button onClick={() => download(file)} className="text-slate-300 hover:text-purple-300" title="Download">
                    <FaDownload size={12} />
                  </button>
                  <button onClick={() => remove(file)} className="text-red-400" title="Delete">
                    <FaTrash size={12} />
                  </button>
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
