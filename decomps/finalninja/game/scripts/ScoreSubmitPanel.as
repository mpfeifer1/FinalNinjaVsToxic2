package
{
   import com.nitrome.highscore.ScoreSubmitPanel;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2005")]
   public dynamic class ScoreSubmitPanel extends com.nitrome.highscore.ScoreSubmitPanel
   {
      
      public function ScoreSubmitPanel()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

