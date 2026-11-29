package
{
   import com.nitrome.highscore.HighScoreBoard;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1992")]
   public dynamic class HighScoreBoard extends com.nitrome.highscore.HighScoreBoard
   {
      
      public function HighScoreBoard()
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

