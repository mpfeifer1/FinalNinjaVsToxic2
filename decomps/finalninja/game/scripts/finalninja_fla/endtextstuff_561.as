package finalninja_fla
{
   import com.nitrome.game.Score;
   import com.nitrome.game.SubmitScoreButton;
   import flash.display.MovieClip;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2091")]
   public dynamic class endtextstuff_561 extends MovieClip
   {
      
      public var submit_score_button:SubmitScoreButton;
      
      public var score_text:TextField;
      
      public function endtextstuff_561()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         this.score_text.text = "your score is " + Score.value;
      }
   }
}

