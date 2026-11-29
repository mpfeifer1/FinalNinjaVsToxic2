package
{
   import com.nitrome.highscore.LetterButton;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2000")]
   public dynamic class LetterButton extends com.nitrome.highscore.LetterButton
   {
      
      public function LetterButton()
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

