import copy
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('memory_compare',Path(__file__).with_name('compare.py'))
memory_compare=importlib.util.module_from_spec(spec)
spec.loader.exec_module(memory_compare)


def receipt(peak, slope=0):
    return {'kind':'rbel-memory-session-v1','platform':'test','fixture_sha256':'fixture',
            'mode':'bounded','peak_rss_bytes':peak,'median_slope_bytes_per_batch':slope,
            'samples':[{'batch':1,'warmup':True},{'batch':2,'warmup':False}]}


class Guardrails(unittest.TestCase):
    def test_observe_without_limits(self):
        result=memory_compare.compare([receipt(100)], [receipt(200)], None, None, None)
        self.assertEqual(result['decision'],'observe')

    def test_explicit_limit_fails_and_paired_median_is_used(self):
        result=memory_compare.compare([receipt(100)]*3,[receipt(100),receipt(130),receipt(140)],10,None,None)
        self.assertEqual(result['decision'],'fail')
        self.assertEqual(result['violations'],['peak_rss'])
        self.assertEqual(result['median_peak_rss_change_percent'],30)

    def test_bounded_slope_and_workload_guard(self):
        result=memory_compare.compare([receipt(100,5)], [receipt(100,25)], None, 10, None)
        self.assertEqual(result['violations'],['bounded_growth'])
        different=receipt(100); different['fixture_sha256']='different'
        with self.assertRaises(ValueError): memory_compare.compare([receipt(100)],[different],None,None,None)

    def test_allocation_gate_and_instrumentation_mismatch(self):
        base={'kind':'rbel-memory-document-v1','platform':'test','document_sha256':'x','heap_probe':True,
              'peak_rss_bytes':100,'seconds_per_op':{'x':1},'allocations':{'x':{'calls':100,'requested_bytes':1000,'live_delta_bytes':0}}}
        candidate=copy.deepcopy(base); candidate['allocations']['x']['requested_bytes']=1200
        result=memory_compare.compare([base],[candidate],None,None,10)
        self.assertEqual(result['violations'],['allocations:x'])
        candidate['heap_probe']=False
        with self.assertRaises(ValueError): memory_compare.compare([base],[candidate],None,None,None)

    def test_proposal_requires_matching_graph_and_optional_limit(self):
        base={'kind':'rbel-memory-proposal-v1','platform':'test','graph_sha256':'g',
              'worker_sha256':'w','fake_sha256':'f','prompt_sha256':'p','turns':3,'warmup':0,
              'median_rss_bytes':100,'median_slope_bytes_per_turn':1}
        candidate=copy.deepcopy(base); candidate['median_rss_bytes']=115
        self.assertEqual(memory_compare.compare([base],[candidate],None,None,None)['decision'],'observe')
        self.assertEqual(memory_compare.compare([base],[candidate],None,None,None,10)['decision'],'fail')
        candidate['graph_sha256']='changed'
        with self.assertRaises(ValueError): memory_compare.compare([base],[candidate],None,None,None)

    def test_invalid_limits_rejected(self):
        with self.assertRaises(ValueError): memory_compare.compare([receipt(100)],[receipt(100)],float('nan'),None,None)

if __name__=='__main__': unittest.main()
